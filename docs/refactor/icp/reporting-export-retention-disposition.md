# Reporting, export, retention and artifact disposition (OD-04)

**Status:** owner-selected documentation-only disposition recorded 17 Dec 2026.
**No report/export parity migration, retention/TTL change, legal-hold
threshold, binary media or R2/object write is approved or enabled by this
document.**

Owner disposition: **mapping docs only**.

- Legacy reports, CSV/spreadsheet exports, dashboards (Directus/Metabase) and
  analytics/ClickHouse projections stay **legacy reference** for this batch;
  no consumer is retired, deleted, migrated or claimed at reporting parity.
- Export/artifact boundaries remain metadata-only notes: no binary media,
  URL fetching, R2/object writes, CID persistence behavior change, spreadsheet
  bridge replacement or export-manifest parity claim is added.
- ClickHouse TTL pruning stays disabled; global analytics/ClickHouse retention
  and legal-hold policy remain owner-input pending with no invented threshold;
  `scripts/check-clickhouse-retention-disposable.py` remains reference.
- Reporting-reader/consent/privacy mapping remains owner-input pending; no
  private evidence/publication projection change is made.
- Per-domain legacy report/view/consumer inventories remain in each retirement
  evidence document and the candidate acceptance check mapping; this document
  is a disposition record, not a port or retirement authorization.
