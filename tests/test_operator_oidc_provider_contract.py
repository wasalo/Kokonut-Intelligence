"""In-process OIDC adapter and operator-session route contract checks."""

from __future__ import annotations

import asyncio
import hashlib
import hmac
import ssl
import sys
import time
from types import ModuleType, SimpleNamespace
from urllib.parse import parse_qs, urlsplit

import pytest

pytest.importorskip("fastapi")
from fastapi.testclient import TestClient  # noqa: E402
from starlette.responses import RedirectResponse  # noqa: E402

from services.gateway.operator_auth import (  # noqa: E402
    CSRF_COOKIE,
    SESSION_COOKIE,
    OIDCOperatorProvider,
    OperatorPrincipal,
    OperatorSession,
)

_SESSION_TOKEN = "synthetic-opaque-session-token"
_CSRF_TOKEN = "synthetic-csrf-token"
_SESSION_HASH = "a" * 64
_LOCATION_ID = "11111111-1111-4111-8111-111111111111"


def _install_authlib_stub(monkeypatch):
    registrations = []

    class _FakeOAuth:
        def register(self, **options):
            registrations.append(options)

        def create_client(self, name):
            return SimpleNamespace(name=name)

    authlib = ModuleType("authlib")
    authlib.__path__ = []
    integrations = ModuleType("authlib.integrations")
    integrations.__path__ = []
    starlette_client = ModuleType("authlib.integrations.starlette_client")
    starlette_client.OAuth = _FakeOAuth
    monkeypatch.setitem(sys.modules, "authlib", authlib)
    monkeypatch.setitem(sys.modules, "authlib.integrations", integrations)
    monkeypatch.setitem(
        sys.modules, "authlib.integrations.starlette_client", starlette_client
    )
    return registrations


def _oidc_settings(ca_bundle=None):
    return SimpleNamespace(
        issuer="https://identity.example.test/",
        client_id="operator-client",
        client_secret="synthetic-client-secret",
        ca_bundle=ca_bundle,
    )


def _signed_wrong_nonce_id_token():
    pytest.importorskip("joserfc")
    pytest.importorskip("cryptography.hazmat.primitives.asymmetric.rsa")
    from cryptography.hazmat.primitives.asymmetric import rsa
    from cryptography.hazmat.primitives.serialization import (
        Encoding,
        NoEncryption,
        PrivateFormat,
    )
    from joserfc import jwk, jwt

    private_key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    private_pem = private_key.private_bytes(
        Encoding.PEM, PrivateFormat.PKCS8, NoEncryption()
    )
    key_id = "synthetic-oidc-nonce-key"
    signing_key = jwk.import_key(
        private_pem,
        key_type="RSA",
        parameters={"kid": key_id},
    )
    now = int(time.time())
    id_token = jwt.encode(
        {"alg": "RS256", "kid": key_id},
        {
            "iss": "https://identity.example.test",
            "sub": "operator-subject-1",
            "aud": "operator-client",
            "iat": now,
            "exp": now + 300,
            "nonce": "attacker-nonce",
        },
        signing_key,
        algorithms=["RS256"],
    )
    return id_token, signing_key


def test_actual_oidc_adapter_registers_discovery_and_s256_pkce(monkeypatch):
    registrations = _install_authlib_stub(monkeypatch)
    provider = OIDCOperatorProvider(_oidc_settings())

    assert provider.client.name == "operator"
    assert registrations == [
        {
            "name": "operator",
            "client_id": "operator-client",
            "client_secret": "synthetic-client-secret",
            "server_metadata_url": (
                "https://identity.example.test/.well-known/openid-configuration"
            ),
            "client_kwargs": {
                "scope": "openid profile email",
                "code_challenge_method": "S256",
            },
        }
    ]


def test_actual_oidc_adapter_adds_custom_ca_without_disabling_verification(monkeypatch):
    registrations = _install_authlib_stub(monkeypatch)

    class _FakeSSLContext:
        check_hostname = True
        verify_mode = ssl.CERT_REQUIRED

        def load_verify_locations(self, *, cafile):
            self.cafile = cafile

    ssl_context = _FakeSSLContext()
    import services.gateway.operator_auth as operator_auth

    monkeypatch.setattr(operator_auth.ssl, "create_default_context", lambda: ssl_context)
    OIDCOperatorProvider(_oidc_settings("/run/oidc-ca/caddy-root.crt"))

    client_kwargs = registrations[0]["client_kwargs"]
    assert client_kwargs["verify"] is ssl_context
    assert ssl_context.cafile == "/run/oidc-ca/caddy-root.crt"
    assert ssl_context.check_hostname is True
    assert ssl_context.verify_mode == ssl.CERT_REQUIRED


class _FakeOIDCClient:
    def __init__(self):
        self.token = {
            "userinfo": {
                "iss": "https://identity.example.test",
                "sub": "operator-subject-1",
                "name": "Synthetic Operator",
                "email": "operator@example.test",
            }
        }
        self.login_session = None

    async def authorize_redirect(self, request, *, redirect_uri):
        self.login_session = dict(request.session)
        request.session["synthetic_oidc_state"] = "synthetic-state"
        request.session["synthetic_pkce_verifier"] = "synthetic-verifier"
        self.redirect_uri = redirect_uri
        return RedirectResponse(
            "https://identity.example.test/authorize?state=synthetic-state",
            status_code=302,
        )

    async def authorize_access_token(self, request):
        state = parse_qs(urlsplit(str(request.url)).query).get("state", [None])[0]
        if state != request.session.get("synthetic_oidc_state"):
            raise ValueError("synthetic OIDC state mismatch")
        return self.token


class _FakeOIDCProvider:
    def __init__(self):
        self.settings = SimpleNamespace(
            issuer="https://identity.example.test",
            state_secret="synthetic-state-secret-with-at-least-32-bytes",
            redirect_uri="https://kernel.example.test/operator/auth/callback",
            session_ttl_seconds=1200,
        )
        self.client = _FakeOIDCClient()
        self.created_claims = []
        self.revoked_sessions = []
        self.active = False
        self.operator = OperatorPrincipal(
            operator_id="22222222-2222-4222-8222-222222222222",
            issuer="https://identity.example.test",
            subject="operator-subject-1",
            display_name="Synthetic Operator",
            email="operator@example.test",
        )
        self.session = OperatorSession(
            session_id="session-id-1",
            csrf_token_hash=hashlib.sha256(_CSRF_TOKEN.encode()).hexdigest(),
            operator=self.operator,
            session_token_hash=_SESSION_HASH,
        )

    def create_session(self, claims):
        self.created_claims.append(dict(claims))
        issuer = claims.get("iss")
        subject = claims.get("sub")
        if (
            issuer != self.settings.issuer
            or not isinstance(subject, str)
            or not subject
            or len(subject) > 255
            or subject == "unprovisioned-subject"
        ):
            return None
        self.active = True
        return self.operator, _SESSION_TOKEN, _CSRF_TOKEN

    def authenticate_request(self, request):
        if self.active and request.cookies.get(SESSION_COOKIE) == _SESSION_TOKEN:
            return self.session
        return None

    def csrf_valid(self, request, session):
        supplied = request.headers.get("X-CSRF-Token", "")
        cookie = request.cookies.get(CSRF_COOKIE, "")
        return hmac.compare_digest(supplied, cookie) and hmac.compare_digest(
            hashlib.sha256(cookie.encode()).hexdigest(), session.csrf_token_hash
        )

    def has_scope(self, operator_id, resource, action, location_id):
        return operator_id == self.operator.operator_id and location_id == _LOCATION_ID

    def list_scopes(self, operator_id):
        assert operator_id == self.operator.operator_id
        return [
            {
                "resource": "mobile_device",
                "action": "read",
                "location_id": _LOCATION_ID,
            }
        ]

    def revoke_session(self, session_id):
        self.revoked_sessions.append(session_id)
        self.active = False


class _AllowRateLimiter:
    def check(self, _key):
        return True

    def retry_after(self, _key):
        return 0


def _client(monkeypatch, tmp_path, provider):
    monkeypatch.setenv(
        "KOKONUT_GATEWAY_AUDIT_SPOOL_PATH",
        str(tmp_path / "operator-oidc-audit.sqlite3"),
    )
    monkeypatch.setenv("KOKONUT_API_KEYS", "")
    monkeypatch.setenv("KOKONUT_API_KEY_SCOPES", "")

    from services.gateway.audit import GatewayAudit

    monkeypatch.setattr(GatewayAudit, "_write_record", lambda _self, _event: None)

    import services.gateway.operator_auth as operator_auth

    monkeypatch.setattr(operator_auth, "create_provider", lambda: provider)
    from services.gateway.app import create_app

    return TestClient(
        create_app(rate_limiter=_AllowRateLimiter()),
        base_url="https://kernel.example.test",
        follow_redirects=False,
    )


def _login(client):
    response = client.get("/operator/auth/login")
    assert response.status_code == 302
    return response


def test_oidc_login_returns_sanitized_503_when_provider_connection_fails(
    monkeypatch, tmp_path
):
    import httpx2

    class _UnavailableOIDCClient:
        async def authorize_redirect(self, request, *, redirect_uri):
            raise httpx2.ConnectError("synthetic provider connection detail")

    provider = _FakeOIDCProvider()
    provider.client = _UnavailableOIDCClient()
    with _client(monkeypatch, tmp_path, provider) as client:
        response = client.get("/operator/auth/login")

    assert response.status_code == 503
    assert response.json() == {"error": "Operator identity provider unavailable"}
    assert response.headers["retry-after"] == "30"
    assert response.headers["cache-control"] == "no-store"
    assert "synthetic provider connection detail" not in response.text


def test_oidc_login_session_and_logout_use_opaque_cookie_contract(
    monkeypatch, tmp_path
):
    provider = _FakeOIDCProvider()
    with _client(monkeypatch, tmp_path, provider) as client:
        login = _login(client)
        assert provider.client.login_session == {"operator_return_to": "/operator/"}
        assert provider.client.redirect_uri == provider.settings.redirect_uri
        assert parse_qs(urlsplit(login.headers["location"]).query)["state"] == [
            "synthetic-state"
        ]

        callback = client.get(
            "/operator/auth/callback?code=synthetic-code&state=synthetic-state"
        )
        assert callback.status_code == 303
        assert callback.headers["location"] == "/operator/"
        assert provider.created_claims == [provider.client.token["userinfo"]]
        assert client.cookies.get(SESSION_COOKIE) == _SESSION_TOKEN
        assert client.cookies.get(CSRF_COOKIE) == _CSRF_TOKEN
        assert "HttpOnly" in callback.headers["set-cookie"]
        assert "Secure" in callback.headers["set-cookie"]
        assert _SESSION_TOKEN not in callback.text

        session = client.get("/operator/auth/session")
        assert session.status_code == 200
        assert session.headers["cache-control"] == "no-store"
        vary_headers = {
            value.strip().lower()
            for value in session.headers["vary"].split(",")
        }
        assert {"cookie", "origin"} <= vary_headers
        assert session.json()["scopes"][0]["location_id"] == _LOCATION_ID

        logout = client.post(
            "/operator/auth/logout",
            headers={"X-CSRF-Token": _CSRF_TOKEN},
        )
        assert logout.status_code == 200
        assert provider.revoked_sessions == ["session-id-1"]
        assert client.get("/operator/auth/session").status_code == 401


def test_oidc_callback_rejects_state_mismatch_without_creating_session(
    monkeypatch, tmp_path
):
    provider = _FakeOIDCProvider()
    with _client(monkeypatch, tmp_path, provider) as client:
        login = _login(client)
        assert parse_qs(urlsplit(login.headers["location"]).query)["state"] == [
            "synthetic-state"
        ]

        callback = client.get(
            "/operator/auth/callback?code=synthetic-code&state=attacker-state"
        )

        assert callback.status_code == 401
        assert callback.json() == {"error": "OIDC login failed"}
        assert provider.created_claims == []
        assert client.cookies.get(SESSION_COOKIE) is None
        assert client.get("/operator/auth/session").status_code == 401


def test_oidc_callback_fails_closed_when_provider_rejects_nonce(
    monkeypatch, tmp_path
):
    provider = _FakeOIDCProvider()

    async def reject_nonce(_request):
        raise ValueError("synthetic ID-token nonce mismatch")

    provider.client.authorize_access_token = reject_nonce
    with _client(monkeypatch, tmp_path, provider) as client:
        _login(client)

        callback = client.get(
            "/operator/auth/callback?code=synthetic-code&state=synthetic-state"
        )

        assert callback.status_code == 401
        assert callback.json() == {"error": "OIDC login failed"}
        assert provider.created_claims == []
        assert client.cookies.get(SESSION_COOKIE) is None
        assert client.get("/operator/auth/session").status_code == 401


def test_authlib_rejects_signed_id_token_with_wrong_nonce(monkeypatch):
    pytest.importorskip("joserfc")
    pytest.importorskip("cryptography.hazmat.primitives.asymmetric.rsa")
    from authlib.integrations.base_client.errors import OAuthError
    from cryptography.hazmat.primitives.asymmetric import rsa
    from cryptography.hazmat.primitives.serialization import (
        Encoding,
        NoEncryption,
        PrivateFormat,
    )
    from joserfc import jwk, jwt
    from joserfc.errors import InvalidClaimError

    private_key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    private_pem = private_key.private_bytes(
        Encoding.PEM, PrivateFormat.PKCS8, NoEncryption()
    )
    key_id = "synthetic-oidc-nonce-key"
    signing_key = jwk.import_key(
        private_pem,
        key_type="RSA",
        parameters={"kid": key_id},
    )
    now = int(time.time())
    id_token = jwt.encode(
        {"alg": "RS256", "kid": key_id},
        {
            "iss": "https://identity.example.test",
            "sub": "operator-subject-1",
            "aud": "operator-client",
            "iat": now,
            "exp": now + 300,
            "nonce": "attacker-nonce",
        },
        signing_key,
        algorithms=["RS256"],
    )
    client = OIDCOperatorProvider(_oidc_settings()).client

    async def server_metadata():
        return {
            "issuer": "https://identity.example.test",
            "id_token_signing_alg_values_supported": ["RS256"],
        }

    async def jwk_set(*, force=False):
        assert force is False
        return {"keys": [signing_key.as_dict(private=False)]}

    monkeypatch.setattr(client, "load_server_metadata", server_metadata)
    monkeypatch.setattr(client, "fetch_jwk_set", jwk_set)

    # Authlib 1.10 wraps Joserfc validation failures in InvalidIDTokenError
    # (an OAuthError); earlier releases propagate InvalidClaimError unchanged.
    with pytest.raises((InvalidClaimError, OAuthError), match="nonce"):
        asyncio.run(
            client.parse_id_token(
                {"id_token": id_token, "access_token": "synthetic-access-token"},
                nonce="expected-nonce",
            )
        )


def test_operator_callback_rejects_signed_wrong_nonce_without_session(
    monkeypatch, tmp_path
):
    id_token, signing_key = _signed_wrong_nonce_id_token()
    verifier = OIDCOperatorProvider(_oidc_settings()).client

    async def server_metadata():
        return {
            "issuer": "https://identity.example.test",
            "id_token_signing_alg_values_supported": ["RS256"],
        }

    async def jwk_set(*, force=False):
        assert force is False
        return {"keys": [signing_key.as_dict(private=False)]}

    monkeypatch.setattr(verifier, "load_server_metadata", server_metadata)
    monkeypatch.setattr(verifier, "fetch_jwk_set", jwk_set)
    provider = _FakeOIDCProvider()

    async def authorize_redirect(request, *, redirect_uri):
        assert redirect_uri == provider.settings.redirect_uri
        request.session["synthetic_oidc_state"] = "synthetic-state"
        request.session["synthetic_oidc_nonce"] = "expected-nonce"
        return RedirectResponse(
            "https://identity.example.test/authorize?state=synthetic-state",
            status_code=302,
        )

    async def authorize_access_token(request):
        state = parse_qs(urlsplit(str(request.url)).query).get("state", [None])[0]
        if state != request.session.get("synthetic_oidc_state"):
            raise ValueError("synthetic OIDC state mismatch")
        claims = await verifier.parse_id_token(
            {"id_token": id_token, "access_token": "synthetic-access-token"},
            nonce=request.session.get("synthetic_oidc_nonce"),
        )
        return {"userinfo": claims}

    provider.client.authorize_redirect = authorize_redirect
    provider.client.authorize_access_token = authorize_access_token
    with _client(monkeypatch, tmp_path, provider) as client:
        login = _login(client)
        assert parse_qs(urlsplit(login.headers["location"]).query)["state"] == [
            "synthetic-state"
        ]

        callback = client.get(
            "/operator/auth/callback?code=synthetic-code&state=synthetic-state"
        )

        assert callback.status_code == 401
        assert callback.json() == {"error": "OIDC login failed"}
        assert provider.created_claims == []
        assert client.cookies.get(SESSION_COOKIE) is None
        assert client.get("/operator/auth/session").status_code == 401
        assert "attacker-nonce" not in callback.text


@pytest.mark.parametrize(
    ("userinfo", "expected_status"),
    [
        (None, 401),
        ({}, 403),
        (
            {"iss": "https://identity.example.test", "sub": "unprovisioned-subject"},
            403,
        ),
    ],
)
def test_oidc_callback_fails_closed_without_verified_provisioned_identity(
    monkeypatch, tmp_path, userinfo, expected_status
):
    provider = _FakeOIDCProvider()
    provider.client.token = {"userinfo": userinfo}
    with _client(monkeypatch, tmp_path, provider) as client:
        _login(client)
        response = client.get(
            "/operator/auth/callback?code=synthetic-code&state=synthetic-state"
        )

    assert response.status_code == expected_status
    assert _SESSION_TOKEN not in response.headers.get("set-cookie", "")
    assert _SESSION_TOKEN not in response.text


def test_oidc_logout_rejects_missing_csrf_without_revoking_session(monkeypatch, tmp_path):
    provider = _FakeOIDCProvider()
    with _client(monkeypatch, tmp_path, provider) as client:
        _login(client)
        client.get("/operator/auth/callback?code=synthetic-code&state=synthetic-state")
        response = client.post("/operator/auth/logout")

    assert response.status_code == 403
    assert response.json()["reason"] == "csrf_validation_failed"
    assert provider.revoked_sessions == []


def test_actual_oidc_adapter_rejects_invalid_identity_claims_before_database(
    monkeypatch,
):
    import services.gateway.operator_auth as operator_auth

    provider = object.__new__(OIDCOperatorProvider)
    provider.settings = SimpleNamespace(issuer="https://identity.example.test")

    def unexpected_database_access(_settings):
        pytest.fail("invalid OIDC claims must be rejected before database access")

    monkeypatch.setattr(operator_auth, "_get_operator_auth_db", unexpected_database_access)
    for claims in (
        {"iss": "https://untrusted.example.test", "sub": "operator-1"},
        {"iss": "https://identity.example.test"},
        {"iss": "https://identity.example.test", "sub": ""},
        {"iss": "https://identity.example.test", "sub": "x" * 256},
    ):
        assert provider.create_session(claims) is None
