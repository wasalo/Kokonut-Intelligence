# Retirement cutover, rollback, and evidence ledger

**Status:** consolidated cutover and owner-decision runbook prepared under the
[domain retirement readiness plan](domain-retirement-plan.md). **No legacy
writer is disabled, no domain is marked retired, no legacy code/data is deleted,
and no production cutover or production acceptance is claimed.** The owner
records every retirement/cutover decision separately.

## 1. Exact-commit evidence ledger (#249–#452)

All run IDs below are checked at the reviewed PR head for the exact merge commit
listed; no run ID is repointed to another commit. Each listed check completed
successfully. The reviewed-head pull_request runs produced the recorded squash
merge commits; separate post-merge push runs are noted below and are not
substituted for reviewed-head evidence.

| PR | Concern | Reviewed head | Merge commit | CI run | Security run | ICP foundation run |
|---:|---|---|---|---:|---:|---:|
| #249 | Domain retirement plan | `14b14d351d07e3905f992efd2fc373b3a9b49fac` | `3a7f4c22589ea9b718a5b03aad8484f2d2595bd4` | `49590890151` | `49590889567` | `49590889745` |
| #250 | Evidence kit | `7a5c65bc7dd4f938efc86f3bcb5aaec17f8beb10` | `cec6965bd22247aab080e3d54579ac2bb77338e9` | `49595704511` | `49595704525` | `49595704752` |
| #251 | Metrics scope (full 137-key coverage) | `3c40b855200f6234cde53e8fb0d55e849d5cb79a` | `f105093c9397100462160d4498f05d05ea98f690` | `49598108653` | `49598108442` | `49598108624` |
| #252 | Synthetic Adelphi fixtures | `247a184518af2f1507f83b3751fb722b7439a7c1` | `dc610b51fb9f9ac2b1c3a8ad190e3b073ba3ba24` | `49603324523` | `49603324459` | `49603324527` |
| #253 | Synthetic import drill | `937d4d521e1f690a859b645a7aa00cd66714d5c7` | `d86276605a8e9ac87d1789e3bff00b8590037fa8` | `49610992150` | `49610991848` | `49610992166` |
| #254 | Farm operations evidence | `542ad716ca0669e9bfc78412efd7e177eb495fd4` | `135c0069e8710d8b468eeb4e9f15884a6d9e0cd1` | `49614447366` | `49614447355` | `49614447528` |
| #255 | Inventory + harvest evidence | `197448f6079a431b4d2bcd1cad8a77252562d069` | `7fbf1d56f54e75cc11312036cc07bc900b97274f` | `49617394877` | `49617394809` | `49617394789` |
| #256 | Traceability evidence | `2140230b5dc4c03e2beef6b7f00f70f3fafdf6a5` | `618ebc96079e54eb5b44af60a14935686de3d468` | `49619927042` | `49619926743` | `49619926716` |
| #257 | True cost + controls evidence | `6ba84afae36b85f70ffd4c66e7f00a2106ca98b1` | `54fcf626974a0d84f5c5f3d939105cb13ed504f7` | `49622338732` | `49622338714` | `49622338751` |
| #258 | 8 Forms of Capital evidence | `5c7dc88a6b8fab53652c89116c6803224075bc30` | `6d7855cd3442ce4081b298bda2a42455c64c15ba` | `49624579622` | `49624579661` | `49624579673` |
| #259 | Governance + strategy evidence | `107b0239edb6378e7cebf95e6b1f8f1d5114dd76` | `97fcfc2d757da73a0fc516a497aff5b688bfb36c` | `49629817209` | `49629817256` | `49629817440` |
| #260 | Analytics + reporting evidence | `29eeb2ae0f55bda91bb7893e5553c2040570333a` | `9a7b3ddafbac96cdb6d58a08aabb62b31891a366` | `49632216695` | `49632216594` | `49632216727` |
| #261 | Workflows + providers evidence | `ff869e72a7f2b31706dde87bf0caa991aa24f590` | `91e970e0c18c8962c6f95f17e167dd44223a8f58` | `49634756113` | `49634756404` | `49634756292` |
| #262 | Supervised agents evidence | `a722bd7c3f26de6116548f505ff77c11cddc04b9` | `0514c8d7c553365020ac8538e1f2fd0a017a7896` | `49643321787` | `49643321815` | `49643321869` |
| #263 | Metrics evidence | `408f0413dcc384ea69d5d2e244c9b6d5408e1a1f` | `778559763a37d8325ac1426b1ac9925e6b7551a9` | `49646511930` | `49646511932` | `49646511936` |
| #264 | Candidate acceptance check mapping | `ec6b81f3115a4f123e478ca40bbccfaeed1998eb` | `bf9fc2d074ca895b3d1b43de57661014e0ae7fba` | `49658171566` | `49658171528` | `49658171545` |
| #265 | Cutover, rollback, and evidence ledger | `76b8c8ddc5c9dadedd8e03344e30570a3e186097` | `1d47cffe0a668287d9ffa877ed9409974920200d` | `49665120161` | `49665120107` | `49665120078` |
| #266 | Harvest publish lifecycle gap fix | `7ef4f3c9a1e54865788d78c66863fba805320f37` | `9ac49a545852223d1085c8c9b8ca8c1988aa28d0` | `49677991450` | `49677991546` | `49677991511` |
| #267 | Forms of Capital dictionary parity fixture | `0acfd6622fb38fbb6b3fabf8a05a04679cc3cc67` | `bb14a6403c9484237ee64ae9cfcf0a8cc359c478` | `49684014638` | `49684014478` | `49684014390` |
| #268 | Provider and outbox client workflow gap fix | `ac02691e653f5ca1a7c5b6f791bf08ee3476f5c8` | `bdefbe0ae55a0724f902b50f28d3957dd91dd0f0` | `49693856808` | `49693856786` | `49693856790` |
| #269 | Retirement ledger refresh after gap fixes | `f47b174b00ede076eac0a1c3d10b7c04227ebefa` | `3988712960d1227f539f9955aebc96c930b1f3b7` | `49696637028` | `49696637111` | `49696636949` |
| #270 | Consolidated owner decision packet | `a22237aac7f7a0874053026ea7fb5f24218d3714` | `746102f444979ac1adf04a99e0ff3bafbd2f63f9` | `49705517634` | `49705517637` | `49705517620` |
| #271 | Metrics readiness classification | `c6ca2d5603862c83793f69bee5fa3e24da93e895` | `09908ff4b599d1f6336f761325e6fd45eb6e08f8` | `49707885574` | `49707885526` | `49707885695` |
| #272 | Forms capital accounting crosswalk | `c663bee3321b3d64b30e7eca124fecf75f857831` | `9bb0957ee076025cddc0ee38b50c050ef27c6676` | `49710477503` | `49710477460` | `49710477451` |
| #273 | Workflows and outbox crosswalk | `a169aadfec156c059d398a51413bb21622b800d9` | `d7d1e67f948c9d7be80973e55d026683d944eb62` | `49717155467` | `49717155412` | `49717155421` |
| #274 | True cost crosswalk | `9875c573d57c0f0e1b9846772b3d9bfe67cb7e17` | `a3642e0e008d8337a002418b15f78eca714ce8d9` | `49721890252` | `49721890238` | `49721890340` |
| #275 | Traceability crosswalk | `3fde89b24aca01cb906fda0484bb0ca18cf0253b` | `667ae671a74dfb57df6870363cdde22c12c36bee` | `49728643145` | `49728643109` | `49728643226` |
| #276 | Farm operations crosswalk | `4d29e74d4c293b6fb69f794a54dbe25b06443e56` | `7c9234851f13255824e34610a0724294842c6537` | `49736395466` | `49736395439` | `49736395383` |
| #277 | Candidate acceptance port triage | `c8abd9e6871a1ab222bae12f3ee3f0f87f96eb3f` | `71c9a970293f50950f60d596c897e931ba4ad667` | `49741096195` | `49741096128` | `49741096197` |
| #278 | Owner-run browser acceptance runbook | `711d0f35efa24f400c360b6211dcf63f5e4f8108` | `e0b64f187bbc170f312f30feca8ce9cb363c886a` | `49830612823` | `49830612594` | `49830613213` |
| #279 | Production readiness evidence templates | `ee8e4bbe15cfc2e5aa72040efb8e49924b06dc39` | `6ddae0272255b131a91e4cfc0629cab495ff4c1e` | `49845579438` | `49845579237` | `49845579094` |
| #281 | First owner decisions, Forms/inventory evidence | `2780f5b9dc2fc128623c9d95fa3656ff92ccd450` | `836c73a233c2dd6d677826dcdca9f5e53c531cd2` | `49878005593` | `49878005681` | `49878005822` |
| #282 | Incremental scope proposals (OD-12/13/14) | `903ce06820e9d1aed3fcdae7490024460d0d0a66` | `ec85b26cd28d75f62585b5a53793a6bdbf1408a4` | `49879159502` | `49879159414` | `49879159619` |
| #283 | Shared core capability authorization guard | `28576208a96425795b3b904dda25e1dc8b14dddb` | `6d2557ec8ab2145c15a0559035d5f94ad1cac0e2` | `49899658030` | `49899657944` | `49899657916` |
| #284 | Farm role capability mapping (OD-06/G3) | `99dbe1abd096722a819cd20408e62ee1b4a91fa0` | `8e308292ecb678abfafbb3ee584f313bf3b585b4` | `49900313744` | `49900313611` | `49900313623` |
| #285 | Flow metric family implementation (OD-03) | `663b2f59764f4384eb6017b419a0bd57354c18d8` | `d84079fade92a5b01d646846f349883e5786209b` | `49902437514` | `49902437435` | `49902437436` |
| #286 | Farm draft edit current core fields (OD-06/G2) | `5d83ce77fae77c281bcb75c46b6b9a522d755255` | `ca59ff340be536af099c5b5ff43a009b71d8d189` | `49931197187` | `49931197369` | `49931197207` |
| #287 | True-cost status and USD amount mapping (OD-13 T2+T3) | `345d06d1f3d94ad471f5f253e996aa4f24a9b3fa` | `8d93e14e33c4ff16c0da27ab54227a8e2cffee9a` | `49920837592` | `49920837607` | `49920837571` |
| #288 | Workflows outbox status mapping (OD-12 W2) | `a2b5fe9f80b46647fd66a5a79f3f958c5eafbbc9` | `548dd596e7cfb74239805ae694962cebd50ddce7` | `49921019223` | `49921019157` | `49921019235` |
| #289 | Outbox delivered_at_ns (OD-12 W1) | `f91379ed55ca1f3e6204d2632ed80cbfd196e472` | `bb51d984e29789099e234f59b37ac0cd006c8540` | `49927852766` | `49927852758` | `49927852759` |
| #290 | Farm selected fields via FarmActivityDetails | `d0aadc646c9e5790660bd276a1f288e91333a7a4` | `e31119aff7543d001b6d91f54a0804c1d1edc3f5` | `49936493491` | `49936493604` | `49936493472` |
| #292 | Remaining owner decision docs | `261d9e3cef13bc45b54677209c00caf75383ead5` | `c217c9ad918cfab4d75777f95aa7f7af7360217d` | `49984726394` | `49984726455` | `49984726373` |
| #293 | Traceability batch lifecycle (OD-14 R6) | `d994338ef0a48c7ebf340dda4e3aa8a672eb13ed` | `5642d10d81d5fac71f43eddf5a4ed7e8678adce6` | `49987138147` | `49987138079` | `49987138141` |
| #294 | True-cost ledger metadata fields (OD-13 T1) | `90097651069276f081101a7ecda050b50840336b` | `cab0e6a62d68a1af498bfe6154bfc869c5507311` | `49993481548` | `49993481387` | `49993481573` |
| #295 | True-cost CapitalFlow parity fields (OD-13 T4) | `997cb121097e9ac1546a9ee1b58d6ac2f97e4fa2` | `a80109db039b0944e8d25c1075ab8ad0b9c29941` | `50000113973` | `50000113670` | `50000113716` |
| #297 | Traceability R1 batch fields (OD-14) | `458ee6f78902946e65fc576a882de8b252d2da38` | `a038f3c228d49cfb02699e562bbda746c2b94975` | `50096366763` | `50096367377` | `50096367142` |
| #298 | Field Collector use-gate disposition (OD-06/G4) | `5072a61f7835bdb5b01114ef890433a696d1600a` | `2eab8f5ab1e6738d7d1d54dc6d0ec201aa7deac7` | `50096718199` | `50096718104` | `50096718247` |
| #299 | Live-provider deferral (OD-08) | `1cd34e6d1888c0f9bc82779bc6670e99852371af` | `4a99b46d4be5a4e1e3cda7c7f7985af8d1cabbef` | `50099852898` | `50099853003` | `50099853894` |
| #300 | True-cost T5 secondary-table proposals | `3a240f8782d38d3a424e961c2f5e88d396a7591d` | `7462ab70b531cfcbce5aa98542eb6464852644d7` | `50100359266` | `50100359390` | `50100358798` |
| #301 | Procurement/supplier comparison scope proposal | `dc5bcba46aafbb837399cba7f7e951f0209d5948` | `40c935f84218fba1de47d1c8d5b797874fb56c2b` | `50100870886` | `50100871313` | `50100871179` |
| #302 | Solution lifecycle scope proposal | `809a9ba1ef5463f19fec7914b25ca41b8254f791` | `d3a9e9ee4b2b718ad434dfa1da0738cd5e00c577` | `50101181778` | `50101181826` | `50101181747` |
| #303 | Ledger refresh through #302 | `5cd942bdeb3cca6be7ac0d75b9b025e9d528b6b8` | `0a667e7d920fd23428bc8dedb208e6eab04b14f8` | `50106878115` | `50106878102` | `50106877679` |
| #304 | Traceability R2 custody fields (OD-14) | `22f24b831f55966ace310486ff31510552ec5b0b` | `134182b299884bafe04d4adbf654f5f6b49cda0d` | `50119933217` | `50119933033` | `50119933109` |
| #305 | Ledger refresh through #304 | `a900eb00e56b2675698802bdd834b61e87c711c9` | `8b093910e6ca5abb42ea36103a673ee3ddf7c118` | `50145906506` | `50145906275` | `50145906637` |
| #306 | Pinned Binaryen wasm-opt packaging pass | `f4a08dddccf74681972194bed9ba09de8ef87f4c` | `f3fa4865700df78d4ad337103054066af94d61f5` | `50163414014` | `50163414047` | `50163413977` |
| #307 | Record owner-selected first slices | `eaf52f372630e076dba0f667f81ae08325e8f769` | `142d70bba578a0b7168c75aa5805139fc2b15fd2` | `50172832740` | `50172832591` | `50172832573` |
| #308 | Ledger refresh through #307 | `bec66ab03f39e8d612d568073f84a204a80ec891` | `6dafa63701cc5d15e801adb5a716d570f71d492a` | `50179121712` | `50179121741` | `50179121773` |
| #309 | Living-wage benchmark core record (OD-13 T5) | `3c0a4ff5c4318c0f6be7d7723148d13faedb7bd1` | `72507f88ec0dc59b84c5856f4f237753d588a6f8` | `50189187854` | `50189187953` | `50189187809` |
| #310 | Ledger refresh through #309 | `0467bfba95c2a68236b64f1b15ef8295752f2251` | `1acde41e131899fb6b8259b9c3560371461c81ba` | `50219455781` | `50219455712` | `50219455938` |
| #311 | Procurement supplier slice (OD-09) | `121ea3755297a4ff2728e5c1ecdc00384686f8e4` | `b11b8bafef87270c2e313e8fea9a32c352bf7347` | `50226446845` | `50226446904` | `50226446803` |
| #312 | Ledger refresh through #311 | `54c1c8d608cc37f29caba852deb5e3a660e8c0f1` | `9bf9e197612a980d25c33b28192a472d4c0aca47` | `50230090118` | `50230090193` | `50230090102` |
| #313 | Solution lifecycle first slice (OD-09) | `6e517d41f733e069bda406f9f0d7f6c5cabc62c4` | `57c7416beb3760d1d856ab5192598a586bbe0bb3` | `50245427944` | `50245427838` | `50245427958` |
| #314 | Ledger refresh through #313 | `8441f67ede65b0c507a11dbc83a4626bda5e2822` | `454f44ae7f3201a0a01dc3d1b4d382f0ef6b4988` | `50250385764` | `50250385471` | `50250385454` |
| #315 | Bio-factory records and metric scope (OD-03) | `c32b16cb273f9eacfe214f3fa0cec23cb3f18704` | `9d9f88103d2186c549ec24147dfe69c62ddf3e67` | `50317411455` | `50317411518` | `50317411395` |
| #316 | Bio-factory source records phase 1 (OD-03) | `d75cd8d6594fbccb1122f66b4f7790485936c174` | `c6644a927659df8aeae3ba632acbadf2c27e4921` | `50327785739` | `50327785670` | `50327785692` |
| #317 | Bio-factory source records phase 2 (OD-03) | `bb3a4d493216aba2686c4adba7f6702f4371a071` | `cb1b9cc59cb565ccae35f3a4da5a90153d89e50a` | `50335845468` | `50335845487` | `50335845871` |
| #318 | Bio-factory metric family (OD-03) | `5f358e809aa0aee7402ef7f132dcbf96dae4c58d` | `eb28b2cd59e339c2e831ba873e332935ab10cb19` | `50376942414` | `50376942216` | `50376942271` |
| #319 | Ledger refresh through #318 | `f6a3135c147ea43c0861abaa608552a865011119` | `24335c8d9d9ac3dae08ab03479890536c2cc4d5d` | `50384990182` | `50384990088` | `50384989993` |
| #320 | Financial resilience metric family proposal (OD-03) | `df371f65489ea3335f3440c040d47250e3b8028b` | `43a76ddb45736ef3ce268bc75ce6ea102c8bfa62` | `50398992548` | `50398992662` | `50398992534` |
| #321 | Financial resilience metric scope (OD-03) | `ab2138cb587b413214395767ba1e5312bce73671` | `b831494c68c4e5eafdf179e2a12a12000cb183d4` | `50403885898` | `50403885911` | `50403885894` |
| #322 | Financial resilience metric family (OD-03) | `527295504e08ee44bc6a8e71af3d020dec373019` | `5efdd38e332efbfe59d2edbeee3cb9e9f472e46b` | `50412449186` | `50412449277` | `50412449827` |
| #323 | Ledger refresh through #322 | `1f2f8617adb94fdb2fa8828bbf8e14e3905b4d48` | `ea105b7daf43591ac48f07c30937bbf6dde60e04` | `50419095272` | `50419095227` | `50419095441` |
| #324 | Capital efficiency metric family proposal (OD-03) | `9f3aed198e7a7cfe5a80d0c8f21652fb41aaaa06` | `e48929fc2f66c1c6dbaeb1ff1eac5f8adbb79fe1` | `50421399184` | `50421399146` | `50421399142` |
| #325 | Demand analysis metric family proposal (OD-03) | `098c9fad1f90ac085f23660b4151b07464f5f9eb` | `6b0e312ce93ea6b385133ba02aa14d6b8714af4d` | `50423686101` | `50423686071` | `50423686050` |
| #326 | IF efficiency metric family proposal (OD-03) | `7d5915fbc10d47877ff96794f1cc6a511bad8d66` | `1489b44548413c8c7c8ef07a707b6126de32a634` | `50425944427` | `50425944408` | `50425944581` |
| #327 | Ledger refresh through #326 | `cf063d3dac9742b551ba00d8e74857bada4a6e7a` | `857c17719d9e2199366e4d7a75a3fa0d9bd6ba57` | `50428587129` | `50428587181` | `50428587194` |
| #328 | Holistic well-being metric family proposal (OD-03) | `4c6678ca8e1803117f85acfbf6b59ac97aca8021` | `a39b4a189d16e9b0d3d0113ace2a2b1997e11f8f` | `50431339737` | `50431339720` | `50431339802` |
| #329 | Model validation metric family proposal (OD-03) | `f41b4b9d61fff8a34679f73028cc8792ddb788a4` | `9c67618327875cfb3f7dbafb6455c6e18cdc0583` | `50433547300` | `50433547176` | `50433547341` |
| #330 | Economic and social metric family proposal (OD-03) | `c00562c7aaf1b90054c54a636a2072319f535337` | `22b2388ec967c219724c968256fc10cccf94a077` | `50442473038` | `50442473051` | `50442473025` |
| #331 | Ledger refresh through #330 | `1cdc90e8e7a90e0db0395e024f1ad66604d9c4f7` | `b663ffd659cfa3263e14b2adbabce8bd536cedfb` | `50449386443` | `50449386418` | `50449386449` |
| #332 | Model validation metric scope (OD-03) | `e04c8ae4cc15dab8807329adc00321c3b4eb8b8f` | `9fdc4d1c8cc3902a73f4cd9f714cc9cb4fe39124` | `50450683502` | `50450683578` | `50450683538` |
| #333 | Model validation metric family (OD-03) | `35272ff77beeb8fc1dc73d67d9e1d05ab32da66f` | `6b1f0a4f03625a2c4ec6673b4533b61ed9855510` | `50455075284` | `50455075260` | `50455075265` |
| #334 | Ledger refresh through #333 | `b2b23fedf8740061348330eafc615d88a5e496a9` | `a2df532ec8b0265c8b5e7cc73ea328a9656d83fe` | `50499397893` | `50499397898` | `50499397901` |
| #335 | Open-source capitalist scaling metric family proposal (OD-03) | `9e41ccd043c6554f37008c3cc4da84a7a2833c1e` | `bd3263cd1a3f096a23b6622f05df531b48cd3ab4` | `50506179291` | `50506179347` | `50506179231` |
| #336 | Open-source capitalist scaling metric scope (OD-03) | `65ecda7d7953af8c2601dd6250749b326164c1ef` | `bf5fb8d36cdb72ef971d2dd41070cdd6696b2dff` | `50509347595` | `50509347578` | `50509347581` |
| #337 | Open-source capitalist scaling metric family (OD-03) | `7867bd4120e17aa6d0da6527d07128835d4f5e2c` | `de5f67f2f79e4e1e2af5bc9c3ffb76a3821ee6ce` | `50515568600` | `50515568300` | `50515568298` |
| #338 | Ledger refresh through #337 | `82b896a6aeb97e9aff8eadcdeb7d4cb8c7ff7c4c` | `22bddd2bc78f808571726252d6f9605d708cab4c` | `50520706786` | `50520706800` | `50520706791` |
| #339 | Economic and social enhancement metric scope (OD-03) | `900297e694f85e7c3bc7566469dd69808006e2e5` | `eddbefecf112e946b15978cb6618340da7e42da5` | `50529451728` | `50529451806` | `50529451496` |
| #340 | Economic and social enhancement metric family (OD-03) | `734e23568a1a2796500e2a736356524653e57850` | `e4ca970f5f82e0660d672af3bb845e9e191ab079` | `50534954260` | `50534954376` | `50534954251` |
| #341 | Ledger refresh through #340 | `2babd9860d293c49cba0c21b1fe5ea48e2ab3bbd` | `f080f4ac4aa4c243c77a4ff14fcd89f1cd364e17` | `50538108972` | `50538108936` | `50538108946` |
| #342 | EBF metric coverage reconciliation (OD-03) | `432642b40403668ad285a7022e917c6d31d4d249` | `f041858bddbc9f3ab01c0d3b4b35c3d4e2e363e8` | `50546857779` | `50546857719` | `50546857939` |
| #343 | Clean-trio and EBF metric proposals (OD-03) | `358dc3286c2c9e8aa3439d911ad4def893df527a` | `6f8c478bf40c588b8dc9cbba94e622e8ffc23951` | `50547932076` | `50547932036` | `50547932023` |
| #344 | Five non-metric domain scope proposals | `c3524fa508e748feda4680567dbf28cb1a90df5e` | `a654b9623b3d9aed05669b5acf151797c83cdd40` | `50548384139` | `50548384138` | `50548384155` |
| #345 | Farm activity details and draft-edit UI | `b373fbbb1eeb069967a6d2f93d02b36ae17b5914` | `b0d7f481c8625d91e77956c8ae709b3b9fb1aca9` | `50547942971` | `50547943015` | `50547943114` |
| #346 | Batch-one metric scope and owner decisions (OD-03) | `b85fa20df8d0a84c40dff6c2f3813bde981ea64a` | `5c48526cdb6768579e0efd198165fbb4b9d45246` | `50549996625` | `50549996534` | `50549996721` |
| #347 | Batch-one metric families (OD-03) | `99545ea0a9d9c4b57fe1822bbb4fce0c27c9bbb6` | `83bb068909aa717f0e56092743ab1ada440e67b0` | `50554066685` | `50554066537` | `50554066541` |
| #349 | Batch-two metric scope and owner decisions (OD-03) | `2ac9f1a80c10a9a5f8e3d5a9ebaa8b779ab74ef3` | `8e99b05fc8c724eb8fd0a72c7591b827b1a859ef` | `50566445967` | `50566446007` | `50566445959` |
| #350 | Role capability mappings for seven domains | `72568f2dff50b0115e9cdf4bcfce5635ff6c5da2` | `a360982a868b539db1631e66df02d00c17438d89` | `50567904222` | `50567904235` | `50567904275` |
| #351 | OD-04 reporting consumer mappings and gap sync | `643447055ee6ebaedfa51115d77b5843bbaf521e` | `99c025a5a42fd0607702947cd32053ea4c1f0497` | `50567912236` | `50567912183` | `50567912121` |
| #352 | Commons liberation, GNH, regenerative outcomes and commons governance metric proposals (OD-03) | `f77701ff2839df7e7bf85ba2483f00cda53b1e1b` | `638a8d6b8bd4949e0c81f56661184c05c0552675` | `50567920406` | `50567920402` | `50567920447` |
| #353 | Ecological modeling, remaining gaps, gap closures, organic/tree/financial proposals and C1/G3 dispositions (OD-03) | `a77e87caff18171f16be0f7d8dca749b731ee1e4` | `3cdf3123d84d72816bfd3d96fc2d84e8bd4e8d77` | `50567927383` | `50567927254` | `50567927335` |
| #354 | True-cost T5 and Forms vocabulary owner packets | `51be5a55074f7489061b77b37675c86c808930e3` | `63f211cd4e647145476117c2b19d9fd873707cfa` | `50567934476` | `50567934370` | `50567934530` |
| #355 | Batch-two metric families (OD-03) | `b2730da3707f482972d7538ffce7fd78a17047d0` | `c862b68da2019d7da895d628a54b663e1f6b640f` | `50570384411` | `50570384595` | `50570384535` |
| #357 | Batch-three metric scope and owner decisions (OD-03) | `4d64ba6bc10d624680bdd7788279c710fd28eec9` | `45dbf2b08eeca799aea84d4c0c9aca56436eb976` | `50582910591` | `50582910600` | `50582910556` |
| #358 | OD disposition gap-register sync | `665785c2c2f4af542057e92ca42e3be0befe7915` | `f2d37a482593dd16d78f8d0bed69cace34cee7ff` | `50583187524` | `50583187525` | `50583187483` |
| #359 | Batch-three metric families (OD-03) | `ef6e93cc37d427d9f580a1ad0c84c3bedd734dd3` | `fd08f02c4f847223225eea36aaaecda9384b452e` | `50585448111` | `50585448092` | `50585448060` |
| #361 | Batch-four metric scope and owner decisions (OD-03) | `3f7ca6a5d415bfefc7c21358e043619240cf1939` | `46af5f9720363d7f29a58ccf9356a4878c7baf9a` | `50590268027` | `50590267975` | `50590268011` |
| #362 | Worker-safety observation core record (OD-13 T5) | `48e6af9aa89cee76d4553f15a93d6d651a51e6a7` | `14f420c7598cd6e5c8636d75d5fdb21a3f665ff3` | `50594428936` | `50594428976` | `50594428939` |
| #363 | Batch-four metric families (OD-03) | `c57367f49b9e1d25b5516c6e52779a626a4a1950` | `f9833ae52e9fe376404e361ffa5ad2dcc9520729` | `50642455852` | `50642455825` | `50642455805` |
| #365 | Batch-five metric scope and owner decisions (OD-03) | `a60467ba07928d527012fb4189b0a68bcbf0f827` | `9914117ee87a7b934a41f342ed1996d4d1ad99db` | `50669745968` | `50669745980` | `50669746003` |
| #366 | Materiality assessment core record (OD-13 T5) | `cc4183b735005bf5af54114377912c8397f767cd` | `11bc0e7ab773fce08d79c0e5cc61dbfd143e8fba` | `50673284853` | `50673284842` | `50673284707` |
| #367 | Batch-five EBF rubric metric families (OD-03) | `a218ccaafb182dc01ec345814644d79f1faee4d6` | `96936b704ba598c900633f38fdf157025503a938` | `50680695680` | `50680695712` | `50680695700` |
| #369 | Batch-six metric scope and owner decisions (OD-03) | `afecf24422d7f3963738574eb710ced7a8cf3ae8` | `e895568bf447f63e0d7dc8d2c669658788de7e71` | `50690826988` | `50690827047` | `50690827073` |
| #370 | Batch-six score_0_10 metric families (OD-03) | `759e4d78b7e90bf3bd64a3c166482d114d8bc269` | `7488243e7dad2949d03ecd50f2b5d03a3074ae71` | `50703400696` | `50703400711` | `50703400727` |
| #372 | Batch-seven metric scope and owner decisions (OD-03) | `b3e6fd08173ecd876d1df36651b36c9d4d3153f1` | `f7c430366d9e53622ca0514a1edb4a52f0512c08` | `50712729293` | `50712729319` | `50712729295` |
| #373 | Batch-seven GNH metric families (OD-03) | `d32ddb5714201c8455f7108ee4fc2335066f4957` | `0838c3121c87325247084a3dfbf7158db4e3cb67` | `50724532738` | `50724532609` | `50724532679` |
| #375 | Batch-eight metric scope and owner decisions (OD-03) | `217685892d477f27cd85e05a7424afef20116d12` | `3106d1a710fa5c19b0dcbf75204bc1a2acf65619` | `50827223645` | `50827223540` | `50827223565` |
| #376 | Batch-eight regenerative outcomes metric families (OD-03) | `3c0dd6dbad0b57db894e8768d4e8ad92c75c65fe` | `f9f48369d229a2b076b8b89185f98d0accdd0e97` | `50853645775` | `50853645879` | `50853645747` |
| #378 | Core Wasm budget raised to 5120 KiB and AGENTS ICP limits | `3228dc05aff2ddb68a8f9cffb5c63dccfbe4a62a` | `f24be0c892f3b8958c52a13d9c7bfa996a1a4d3a` | `50883259634` | `50883259587` | `50883259824` |
| #379 | Batch-nine ecological modeling scope and owner decisions (OD-03) | `de69a0d617624c1f5817e1ef601b0b654d9df148` | `f7a0f27e7f0f65d10cfbebb6b7fac246242835b8` | `50893649157` | `50893649332` | `50893648982` |
| #380 | Batch-nine ecological modeling metric families (OD-03) | `2ce6c50432250af78bed2dec1276525b3d48120f` | `d0dd0713a1e120d52ac8a96d6f88f7e21cb71f48` | `50896287367` | `50896287369` | `50896287644` |
| #382 | Batch-ten ecological modeling v2 scope and owner decisions (OD-03) | `7d10b11577fe5f9d144b07fa87653f09cf375fb8` | `88c3b70f4ff6c1598841ae375e8e58d64fedb704` | `50910387296` | `50910387619` | `50910387253` |
| #383 | Batch-ten ecological modeling v2 metric families (OD-03) | `13a3bd0172b77ea5528f1e83449ca47a4d4a81b3` | `a79d64dfe80f407a9c306a9d157efd5c13df051c` | `50935987783` | `50935987694` | `50935987897` |
| #384 | Authlib 1.10 OIDC nonce error-shape test compatibility | `ba49a5276f949faae449d3f354571c257203b5da` | `97339c9c42a7534f5be0d04920aa38666628b9df` | `50923623336` | `50923623329` | `50923623350` |
| #386 | Scoped pip-audit exception for unfixed Pillow CVE-2026-137940 | `820cd1665aa9c6bf41193b584841a32ee67c1647` | `e54157d31447651065f525c0b57fcd60e057f5ad` | `50945086172` | `50945086093` | `50945086050` |
| #387 | Batch-eleven gap closures scope and owner decisions (OD-03) | `f122c447fcfc6f2f3e97a33f9d489b2e2866e414` | `8d66946287db0bb41c6a355fc5021190303026d4` | `50952081802` | `50952081822` | `50952081796` |
| #388 | Batch-eleven gap closures metric families (OD-03) | `bbe4aa5d11c5120de33cb4f911ab27bcb07d433f` | `bd4f8efc71ac50059e176574b39f615a78df395c` | `50960785413` | `50960785381` | `50960785648` |
| #390 | Batch-twelve remaining gaps scope and owner decisions (OD-03) | `67ef376139800d7f6240cc975f0f8ada4d58cc28` | `4bd2e2677069da9013d62ee6571fdf60123a0d06` | `50973142572` | `50973142656` | `50973142599` |
| #391 | Batch-twelve remaining gaps metric families (OD-03) | `c6009f7b1d3a5061f45439c657605bef9db27cfd` | `748cf04726da76094e159e01e172832a25806048` | `50978687069` | `50978686967` | `50978686981` |
| #393 | Batch-thirteen organic/tree/financial scope and owner decisions (OD-03) | `beb4c48b73376f39f93679db230efd860c4156c6` | `38c839f50947645f3514e58f95a7d6eca8924c75` | `50986548856` | `50986548739` | `50986548803` |
| #394 | Batch-thirteen organic/tree/financial metric families (OD-03) | `c4730d66aa711161ff928fa06cfb8cd717135c72` | `988377e8668310616d78bdc2608f61329426d9d2` | `50995427360` | `50995427422` | `50995427366` |
| #396 | Batch-fourteen IF efficiency scope and owner decisions (OD-03) | `958eba8463798d26208e88f02165fec7e554daf5` | `30e546469bb348e2c9a3476bc7676b8c91ae2b53` | `51121788727` | `51121789050` | `51121788674` |
| #397 | Batch-fourteen IF efficiency metric families (OD-03) | `43535df9a6b1292e38e14a14a2ccff438c6d10f4` | `de09e8137a9a000286d9b0d77160ecf3ef231774` | `51136056331` | `51136056321` | `51136056410` |
| #399 | Batch-fifteen demand-analysis leftovers scope and owner decisions (OD-03) | `81be9a1a16babb759780093056e7ef9292313b0d` | `ae8b08a1801d07a4a56087c31890b991bab22b1b` | `51149358935` | `51149359221` | `51149359069` |
| #400 | Bound wasm-opt inlining below ICP function complexity limit | `137eeb565e8dd8ebf89f54fa325536e44b801593` | `fd7ebdf1a1a9eb7396f6e0d2054f57245825f9b6` | `51200205710` | `51200205712` | `51200205935` |
| #401 | Batch-fifteen demand-analysis leftover metric families (OD-03) | `906fd3fc25f3e71e459822bc5d74a7a144bc4a82` | `bea4f9690e7257f27155a9124456327a9989c898` | `51228275104` | `51228275042` | `51228275012` |
| #403 | Batch-sixteen legacy 000 currency scope and owner decisions (OD-03) | `5ec90d66860a77ba4b827f1025f5ecb8adf0ee2a` | `5ccb2c1318f10299ef9c842151b84013be85bfe3` | `51242572499` | `51242572493` | `51242572568` |
| #404 | Batch-sixteen legacy 000 currency metric families (OD-03) | `babd56b0ae518098d2b34b9fd34c1229db3e07db` | `85734fe551962e589577f12f2bf8ce518a60f80c` | `51251769572` | `51251769845` | `51251769569` |
| #406 | Batch-seventeen legacy 000 non-currency scope and owner decisions (OD-03) | `cddca2452528be8f3b6d962cd640e2cb3c40b6b1` | `bd60978f85c6fae8534e67795c97c9ea18c9c06e` | `51264871851` | `51264871776` | `51264871867` |
| #407 | Batch-seventeen legacy 000 non-currency metric families (OD-03) | `db92a3a34a1f91985aa9ef41ea6420a48eeee7a3` | `b4078301f0f47564f8527a501a8f24e51f6bf926` | `51275080779` | `51275080689` | `51275080638` |
| #409 | Batch-eighteen financial enhancements scope and owner decisions (OD-03) | `76c79cdaae736c1c0bdafda1142fd733092dd4da` | `2c171ab7e72dd0786153ffe2e08ff83d64a59cb0` | `51371273637` | `51371273214` | `51371273227` |
| #410 | Batch-eighteen financial enhancement metric families (OD-03) | `011ba3fe51e1543d72f44195dfd53a1d6f633601` | `20486b02b34160424fb5ade0396edcf2f0ac07d7` | `51387811476` | `51387811165` | `51387811377` |
| #412 | Batch-nineteen regenerative/IF deferred scope and owner decisions (OD-03) | `d22d7613b1444028050de8e17945db4f2b60b817` | `94371f27fb59a3852fff7d1e34328a3ff9169891` | `51400857847` | `51400857929` | `51400857927` |
| #413 | Batch-nineteen regenerative/IF deferred metric families (OD-03) | `0a80616796559b70d7127bf40cb26f430b772a44` | `f1cf2d8b51d497a294d39e31487002008b7d0501` | `51411280035` | `51411281086` | `51411280283` |
| #415 | Batch-twenty governance/risk/tCO2e scope and owner decisions (OD-03) | `7f2dc51919bb78e1583f64c7433f5d50032a9fa5` | `4d18bcfeb7696d5588b9338f95da4bc06d78f319` | `51430518605` | `51430519098` | `51430518486` |
| #416 | Batch-twenty governance/risk/tCO2e metric families (OD-03) | `c7ceddb1e9f524ee019c6ebfe47acfc43d3b7e1c` | `1b24ef316f5fc79c5a953ea6ce68e6c5e97ee615` | `51445811490` | `51445811404` | `51445811454` |
| #418 | Batch-twenty-one organic readiness and wallet retention scope and owner decisions (OD-03) | `417e8cf111aeba69919a4b2d26108e0bd907ab70` | `40f3ad59c1639cb8497a2d4c895a04a74b06fe3b` | `51459006191` | `51459006048` | `51459006005` |
| #419 | Batch-twenty-one organic readiness and wallet retention metric families (OD-03) | `fad6bffe1ae8d3ecb24c897738f60b5ea1ffe6c3` | `ec60b3720170356ac8adc05eae7c6446566a575f` | `51470893015` | `51470892910` | `51470892974` |
| #421 | Phase 8 domain closure and retirement readiness plan (owner decisions) | `befec2bcc7e6020f5b4f2d336c9d4fecb16187e0` | `106868c460a790d52fe2e3a970b62bfca8cfc800` | `51487938189` | `51487938190` | `51487938041` |
| #422 | Metrics Wave 0 gap dispositions and owner decisions | `629d86b39218565411f2784cc23a43b30229e022` | `1b9a87d2875e2320d6df79cc627800ca9ab6ac0c` | `51491343201` | `51491343272` | `51491343445` |
| #423 | True cost T5 LCA assessment and GRI disposition scope | `f489aa5a0f9d3219abdaa0a54610ee28a4ca820b` | `4ea5ea33301763efefedec748e7d2bf4b63b2169` | `51495250255` | `51495250288` | `51495250211` |
| #424 | True cost T5 LCA assessment core record (OD-13) | `ea452b11d021799ed47aaf0d15df7b6e1b401783` | `541f6760940cf9d7d43ed66d0a16de915850799d` | `51504313797` | `51504313854` | `51504313804` |
| #426 | Traceability R3–R7 scope and owner decisions (OD-14) | `2ffbee73621de1fc9f628475f94f41bb47d1d4af` | `f8a29aaf16416b7ec236ae59ff7e6a5f826270e2` | `51514135536` | `51514135755` | `51514135517` |
| #427 | Traceability R3 quality measurement fields (OD-14) | `78d9fc613228584ea8dc61d83de8fe4cbf7de416` | `a4d292ed5040c17a6b9088b523df626185288c7b` | `51525516291` | `51525516280` | `51525516378` |
| #428 | Traceability R4 certificate fields (OD-14) | `c9e01833f05e0c066edb77d231b078d2724703e3` | `be8b5fcce9c76c20eb6991f5424f2d199173ccd3` | `51541578710` | `51541578884` | `51541578810` |
| #429 | Traceability R5 provenance fields (OD-14) | `900b3f0f3c58ea3933b701aab878682d32336ec2` | `57f075c97e1b651a394a90d6c47bc20cb3391291` | `51631452260` | `51631452136` | `51631452115` |
| #431 | Inventory and harvest wave-three IH1–IH6 scope and owner decisions (OD-07) | `e7dbd8f6475831b2753576eee073bf9fb4443a3b` | `095bd3eff1a228a32f6afc4da688086aa1e311c7` | `51639293291` | `51639293336` | `51639293304` |
| #432 | Inventory IH1 item business fields (OD-07) | `8ecd7dc6ce3506e59d38232af2f882e6808357c3` | `f7b713882504fe9454b05182fc4971e1d0ca172a` | `51649107822` | `51649107702` | `51649107780` |
| #433 | Inventory IH2 harvest fields (OD-07) | `ce3c5bf52cfedcf2b7003cac94679e553fb89777` | `5635914e56d1fed51aa53b151a7809040febbe23` | `51667731900` | `51667731888` | `51667731871` |
| #434 | Inventory IH3 harvest handling record (OD-07) | `da6c0635368b5bc1211374a30d9b25150a1b9d90` | `207807ac00ff32a3c0a4101c53ff7dbe06b806c1` | `51678566150` | `51678566143` | `51678566140` |
| #436 | Workflows + providers W5 worker/operator identity mapping (OD-12) | `af9c99cdf167666421632c2505abb39da8b2832f` | `a0ffc26696f1dd12c692645627ae59d854023b8a` | `51721508095` | `51721507995` | `51721507958` |
| #438 | Workflows W4 schedule definition fields explicit deferral (OD-12) | `53b186639f4dcbf45f0c6e4639812301d4b16a4a` | `07cf9b437e9d91b8d89b10682bf40f910c731b6b` | `51729303002` | `51729302918` | `51729303032` |
| #440 | Workflows W6 observability and reporting explicit deferral (OD-12) | `28be454ec475bab93ba5088557d4a184f48d804c` | `6444070a56f254e087453c92eb8089852f1021f9` | `51737448321` | `51737448292` | `51737448230` |
| #442 | Supervised agents SA3 operator/worker identity mapping (Wave 5) | `f679ac62fd5559885778adf7a0d21c1ced88de22` | `890df2d566f2a61fc405117510cbbd3b4cd35c44` | `51815257539` | `51815257547` | `51815257543` |
| #444 | Supervised agents SA5 provenance/reporting disposition (Wave 5) | `ac1348f6fd30cc3f5aef54b66d21bfb35cb60ee9` | `9e74233f7d701c5684f1c79255055cbfcbbe0d15` | `51820681703` | `51820681684` | `51820682218` |
| #446 | Supervised agents SA6 consumer/browser mapping (Wave 5) | `d5b6c0f7adbadd9168a1fd6a9cd6453daa68d063` | `b175e091629856ba46992479a485f2d70508431b` | `51846626887` | `51846626912` | `51846626939` |
| #448 | Supervised agents SA1 legacy agents/manifests/task disposition (Wave 5) | `775251a4bbf3f6ae5a85125532374edc5a8a714d` | `d18e6bd0d1d6d319f7531bb0a4abc25eca242b23` | `51851431967` | `51851431928` | `51851431884` |
| #450 | Supervised agents SA4 safety and write-boundary disposition (Wave 5) | `b423a812c92a2f61d2ecc76378188a8124c35411` | `3221d3f2ac988eef6a495f07366a93eed42897cf` | `51859380577` | `51859380563` | `51859380520` |
| #452 | Supervised agents SA2 task/provenance fields disposition (Wave 5) | `7cd4eafb6a607816b2ae4924cc9fbe3d3ae6fe1b` | `b91e170af5797c80b4c154fa631205280e6b107b` | `51863700941` | `51863700904` | `51863700896` |

The evidence documents themselves contain the exact source/test/budget
references for each domain; this ledger records the review/merge facts.

### Post-merge push-run observations

This section records observed post-merge push runs without modifying or
repointing any reviewed-head run ID:

- **#251:** post-merge push Security run `49603316839` failed `gitleaks` on
  synthetic fixture `record_key` lines added earlier. The reviewed PR-head
  Security run `49598108442` succeeded, and #252 then added the narrow
  `.gitleaks.toml` synthetic-fixture allowlist; later observed merge push
  Security runs (`#253`, `#265`, `#266`, `#267`, `#268`) pass.
- **#253:** post-merge push CI run `49614282872` completed `cancelled` with no
  jobs recorded; reviewed PR-head CI run `49610992150` and post-merge push
  Security/ICP runs `49614282807`/`49614282753` succeeded. No replacement run
  is claimed for the cancelled push run.

## 2. Per-domain state and owner decision matrix

All ten domain documents are at **evidence-collection** with **owner decision:
pending**. None is evidence-ready or retired yet because blocking gaps remain.

| Domain | Evidence document | Current blocker themes | Owner decision |
|---|---|---|---|
| Farm operations | [farm-operations.md](retirement/farm-operations.md) | OD-06 selected fields implemented (G1 selected subset; extras owner-deferred), draft-edit implemented (G2 closed), role mapping recorded (G3), Field Collector use-gate kept Field Collector/import owner scope (G4 closed); reporting/consumer cutover; signed-in Orca pass | pending |
| Inventory + harvest | [inventory-harvest.md](retirement/inventory-harvest.md) | Unit aliases owner-approved OD-07; IH1 bounded inventory attributes, IH2 harvest notes/evidence_hashes and IH3 bounded HarvestHandlingRecord implemented 23 Dec 2026 in [inventory fields](inventory-harvest-inventory-fields.md), [harvest fields](inventory-harvest-harvest-fields.md) and [harvest handling record](harvest-handling-record.md); IH4 role mapping recorded in [role capability mapping](inventory-harvest-role-capability-mapping.md); IH5 reporting/consumer deferred; IH6 Orca pass open | pending |
| Traceability | [traceability.md](retirement/traceability.md) | OD-14 R6 batch lifecycle implemented (`BatchStatus`, owner-only `transition_batch_status`, append-only `BatchStatus` events, exact transitions/terminal states); R1 bounded batch fields (`crop_name`, `variety`, `organic`, `expiry_date`, `notes`) and R2 bounded custody fields (`transfer_method`, `vehicle_id`, `notes`) implemented; R3 quality measurements, R4 non-chain certificate metadata and R5 provenance mapping + location_name implemented 23 Dec 2026 in [traceability-quality-fields.md](traceability-quality-fields.md), [traceability-certificate-fields.md](traceability-certificate-fields.md) and [traceability-provenance-fields.md](traceability-provenance-fields.md); R7 reporting/consumer scope deferred in [traceability-secondary-consumer-disposition.md](traceability-secondary-consumer-disposition.md); reporting/consumer cutover; Orca pass | pending |
| True cost + controls | [true-cost.md](retirement/true-cost.md) | OD-13 T2+T3 status/USD mapping, T1 bounded metadata (`cost_subcategory`, `affected_population`, `uncertainty_level`), T4 `CapitalFlow` fields (`location_id`, `flow_type`, `status`, `source_record`, `created_by`, `created_at_ns`) T5 bounded living-wage benchmark record (`LivingWageBenchmark`, create/supersede, one active row per location, agent rejection, replay/audit/paging/tenant isolation) bounded worker-safety record (`WorkerSafetyObservation`, create/forward-only status update/get/list, agent rejection, replay/audit/paging/tenant isolation) and bounded materiality assessment record (`MaterialityAssessment`, create/Draft->Published publish/get/list, derived priority, agent rejection, replay/audit/paging/tenant isolation) implemented; LCA assessment Option A implemented 23 Dec 2026 in [lca-assessment.md](lca-assessment.md); GRI indicator Option B reporting-only/deferred 23 Dec 2026 in [gri-indicator-disposition.md](gri-indicator-disposition.md); T6 reporting owner-decision pending; Gateway/analytics/report consumers; Orca pass | pending |
| 8 Forms of Capital | [forms-capital.md](retirement/forms-capital.md) | Canonical Green Paper dictionary authoritative/legacy-only keys rejected (OD-05); legacy extras owner-deferred (OD-11); legacy reports/consumers; Orca pass | pending |
| Governance + strategy | [governance-strategy.md](retirement/governance-strategy.md) | Broader legacy governance/Delphi/strategy surfaces and role scopes; reporting; Orca pass | pending |
| Analytics + reporting | [analytics-reporting.md](retirement/analytics-reporting.md) | Legacy projection/report/retention/export artifact mapping; consumer cutover; Orca pass | pending |
| Workflows + providers | [workflows-providers.md](retirement/workflows-providers.md) | W2 status mapping and W1 delivered_at_ns implemented for OD-12; W5 mapping-only recorded 24 Dec 2026 in [role capability mapping](workflows-providers-role-capability-mapping.md) (legacy operator scopes and worker/operator DB logins map to owner/member `ReadGovernance`/`ManageGovernance`; no standalone external worker identity/DB-login role/location grant/role template; per-attempt history deferred); W4 legacy schedule definition/state fields explicitly owner-deferred 25 Dec 2026 in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md) (bounded due-at schedules retained; no cron/dependency/overlap/window engine, command args or enable/disable toggle); completion metadata (W3) remains deferred/owner-gated; W6 observability/reporting explicitly owner-deferred 25 Dec 2026 in [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md) (legacy metrics/dashboards reference; no telemetry pipeline/reporting parity); live providers explicitly deferred (sandbox-only); Orca pass | pending |
| Supervised agents | [supervised-agents.md](retirement/supervised-agents.md) | SA3 mapping-only recorded 25 Dec 2026 in [role capability mapping](supervised-agents-role-capability-mapping.md) (legacy ai_summary scopes, worker identities/readers, worker CLI receipt-gated writes and worker task attribution/request/result receipts map to existing controller/owner-delegation/human-review capabilities; no standalone worker identity model/credentials/role template/location grant; worker receipts/attempt history deferred; G2 partially-decided with consumer cutover open); SA5 explicit provenance/reporting deferral recorded 25 Dec 2026 in [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md) (G4 deferred-owner-decision); SA6 consumer/browser mapping-only recorded 25 Dec 2026 in [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md) (consumer/rollback mapping recorded; all consumers legacy reference/owner-gated; no cutover/deletion; rendered /ops/agents tests functional only; G5 Orca gate remains open under OD-02); SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md) (G1 deferred-owner-decision); SA4 mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md) (legacy safety policies/collections/triggers/source-reader/write-boundary inventory remain legacy reference/deferred; core closed rules/human gates unchanged; G3 deferred-owner-decision; no new policy/threshold/trigger/role/test ported); SA2 explicit deferral recorded 25 Dec 2026 in [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md) (legacy task/AI-summary/source-reference/result-replay/risk fields remain legacy reference; core AgentTask/AgentProvenance/AgentAction unchanged; no new field/type/bounds/digest); only G5 Orca gate remains open under OD-02 | pending |
| Metrics | [metrics.md](retirement/metrics.md) | Full 141-key coverage: 141 implemented, 0 not_ported; classification A141/B0/C1 0/C2 0; flow family implemented (OD-03 confirmed); bio-factory family (6 keys + 5 minimal source records) confirmed 18 Dec 2026, all five source records and all six formulas implemented; financial-resilience family (5 formulas; `scaling_readiness_score` implemented 20 Dec 2026) selected and implemented 18 Dec 2026; model-validation family (2 formulas) selected, metadata confirmed and implemented 19 Dec 2026; open-source capitalist scaling family (8 formulas) selected, metadata confirmed and implemented 19 Dec 2026; economic and social enhancement family (2 formulas) selected, metadata confirmed and implemented 19 Dec 2026; batch-one ten-key family (capital efficiency arithmetic 5, containers 2, grant network 2, emergency response 1) selected, metadata confirmed and implemented 19 Dec 2026; batch-two seven-key family (demand-simple 4, well-being arithmetic/count 3) selected, metadata confirmed and implemented 19 Dec 2026; batch-three seven-key family (numeric commons governance 7; `community_veto_enabled` deferred) selected, metadata confirmed and implemented 19 Dec 2026; batch-four six-key family (numeric commons liberation 6; `pseudonymous_participation_enabled` and `landlord_dependency_risk_level` deferred) selected, metadata confirmed and implemented 19 Dec 2026; batch-five eight-key family (EBF rubric scorecard 8; new `score_0_10` unit scale 1; stored-score pass-through) selected, metadata confirmed and implemented 19 Dec 2026; batch-six six remaining `score_0_10` keys (reuse `score_0_10` unit scale 1; stored-score pass-through) selected, metadata confirmed and implemented 20 Dec 2026; batch-seven seven-key GNH family (three `score_0_10` pass-throughs, one count pass-through, three percent scale 2 half-even ratios) selected, metadata confirmed and implemented 20 Dec 2026 (`fossil_energy_displacement_estimate` deferred pending tCO2e/factor metadata); batch-eight five-key regenerative outcomes family (three percent ratios, one `score_0_10` pass-through, new `hectares` scale 4 pass-through) selected, metadata confirmed and implemented 21 Dec 2026 (`species_diversity_delta` and `soil_carbon_delta_t_ha` deferred pending metadata); batch-nine four-key ecological modeling family (count scale 0 pass-through, ratio scale 4 half-even, percent scale 2 half-even average, new `index` scale 4 half-even) selected, metadata confirmed and implemented 21 Dec 2026; batch-ten four-key ecological modeling v2 family (two percent scale 2 half-even averages, new `kg_per_hour` scale 4 half-even, existing `index` scale 4 half-even) selected, metadata confirmed and implemented 21 Dec 2026; batch-eleven three-key gap closures family (new `kg` scale 4 signed difference, new `species_per_ha` scale 2 half-even ratio, new `mm` scale 2 signed difference) selected, metadata confirmed and implemented 21 Dec 2026; batch-twelve six-key remaining gaps family (new `kg_per_day` scale 4 half-even average, existing `ratio` scale 4 half-even, new `percentage_per_day` scale 2 half-even average, new `events_per_day` scale 4 half-even, new `token_amount` scale 8 pass-through, new `score_0_1` scale 4 pass-through) selected, metadata confirmed and implemented 21 Dec 2026; batch-thirteen organic/tree/financial three-key family (Percent scale 2 half-even ratio, new `trees_per_hectare` scale 2 half-even ratio, Percent scale 4 pass-through bounded 0 < value <= 50) selected, metadata confirmed and implemented 21 Dec 2026; batch-fourteen seven-key IF efficiency family (new `kg/m³`/`kg/kWh`/`kg/kg`/`kg/ha` scale 4 half-even and Percent scale 2 half-even ratios) selected, metadata confirmed and implemented 21 Dec 2026; batch-fifteen three-key demand-analysis leftover family (existing `ratio` scale 4 half-even, existing `USD` scale 2 pass-through, new `score` scale 2 difference) selected, metadata confirmed and implemented 21 Dec 2026; batch-sixteen ten-key legacy 000 currency family (reuse existing `USD` scale 2 pass-through of u64 aggregate cents, signed i64 baseline pass-through, and checked signed `net_crop_revenue`/`crop_noi` differences) selected, metadata confirmed and implemented 23 Dec 2026; batch-seventeen four-key legacy 000 non-currency family (existing `count` scale 0 pass-through/difference and `percent` scale 2 half-even contracts) selected, metadata confirmed and implemented 23 Dec 2026; batch-eighteen three-key financial enhancements family (bounded 2..=6 period signed USD-cent series with exact rational rounding; existing `USD` scale 2 NPV and `percent` scale 4 IRR/MIRR) selected, metadata confirmed and implemented 23 Dec 2026; batch-nineteen four-key regenerative/IF deferred family (existing `tonnes_per_ha`/`USD/hectare`/`score` units plus new `delta` scale 4) selected, metadata confirmed and implemented 23 Dec 2026; batch-twenty four-key governance/risk-level/tCO2e family (new `boolean`/`risk_level` scale 0 and `tCO2e` scale 6 units) selected, metadata confirmed and implemented 23 Dec 2026; batch-twenty-one final two keys (`organic_readiness_score` stored-score pass-through `score` scale 2; `wallet_retention` percentage `percent` scale 2 half-even ratio) selected, metadata confirmed and implemented 23 Dec 2026; calculators/helpers; reporting; Orca pass | pending |

Owner-selected slices recorded 17-18 Dec 2026 (no domain retired): OD-13 T5
bounded living-wage benchmark record, OD-09 bounded `supplier_profile` +
`supplier_quality_assessment` procurement slice, and OD-09 canonical solution
identity + append-only `discovered` lifecycle event slice implemented;
remaining procurement tables/formulas and solution lifecycle graph/operations
stay deferred/pending.

Owner decision values remain restricted to **proceed / repeat-evidence / defer
/ stop**; an agent never fills them. The Metrics scope decision (full coverage)
is recorded in [metric-retirement-scope.md](metric-retirement-scope.md).
Remaining owner inputs and decisions are consolidated in the
[owner decision packet](owner-decision-packet.md).

### Merged focused gap-fix PRs

| PR | Domain | Closed gap | Remaining work |
|---:|---|---|---|
| #266 | Inventory + harvest | G4: `HarvestStatus::Published`, human `publish_harvest` gate, Draft/Submitted/Verified rejection, terminal guards, Candid/bindings sync, PocketIC test evidence | G1–G3, G5–G7 remain open; canonical source/units/reporting/browser/production owner inputs remain |
| #267 | 8 Forms of Capital | G1: side-by-side canonical/legacy dictionary parity fixture and test recorded | G6 added for owner/domain reconciliation of `material`/`health` vs `manufactured`/`spiritual`, naming, and shared-key order; G2–G5 remain open |
| #268 | Workflows + providers | G3: `/ops/providers` Control Plane provider config/sandbox request/receipt/independent disposition/outbox reconciliation route with data and rendered tests | G1, G2, G4–G6 remain open; live-provider decision and signed-in browser capture remain owner gates |

### Phase 8 readiness and crosswalk tranche (#270–#279)

| PR | Concern | Outcome / remaining dependency |
|---:|---|---|
| #270 | Consolidated owner decision packet | OD-01–OD-14 documented with owner-only response record; all responses pending |
| #271 | Metrics readiness classification | 137 keys classified: 3 implemented, 110 source-record-present/OD-03 pending, 15 C1/9 C2 source gaps; no key ready to port |
| #272 | Forms capital accounting crosswalk | G2/G3 field/computation facts recorded; owner decision OD-11 for field/lifecycle/computation parity; credit ledger intentionally outside Forms scope |
| #273 | Workflows/outbox crosswalk | G1/G4 columns/fields/status/secondary tables recorded; owner decision OD-12 for mappings/status/worker/audit |
| #274 | True cost crosswalk | G1/G3 field/table/computation/views recorded; owner decision OD-13 for mappings/unmapped tables/reporting/CapitalFlow |
| #275 | Traceability crosswalk | G1–G4 fields/lifecycle/secondary tables/views recorded; owner decision OD-14 for mappings/lifecycle/consumers |
| #276 | Farm operations crosswalk | G1–G4 fields/draft-edit/use-gate/role facts recorded; OD-06 broadened for field/relationship/draft-edit/use-gate/role/consumer decisions |
| #277 | Candidate acceptance port triage | 18 non-mapped checks triaged (12 mapped-existing, 9 partially-mapped, 7 port-needed, 2 owner-decision); deletion blocked |
| #278 | Browser acceptance runbook | Owner-run signed-in Orca route/role/evidence checklist and deferral process; gate remains open |
| #279 | Production readiness evidence | Owner-run backup/restore/canary/rollback templates and security/crypto/domain/operations review packets; all fields pending |

### Owner-decision implementation tranche (#281–#347)

| PR | Concern | Outcome / remaining dependency |
|---:|---|---|
| #281 | First owner decisions + Forms/inventory evidence | OD-03 flow metadata confirmed, OD-05/07/11 recorded, OD-06 selected fields/draft-edit direction; Forms G6 closed, inventory G3 closed; all domains owner-decision pending |
| #282 | Incremental scope proposals | OD-12/13/14 candidate slices/questions recorded for owner selection |
| #283 | Shared core capability guard | 79 identical capability checks collapsed to helper; wasm reduced 40.6 KiB to preserve 4096 KiB budget |
| #284 | Farm role capability mapping | OD-06/G3 mapping all legacy role templates to owner/member capabilities recorded |
| #285 | Flow metric family implementation | `governed_lead_time_days` + `rework_rate_pct` implemented with differential fixtures/tests; manifest 5 implemented keys |
| #286 | Farm draft edit | Draft-only current core field edit with reason/replay/conflict/plot scope/audit; G2 closed |
| #287 | True-cost T2+T3 mapping | Legacy status mapping and exact NUMERIC(12,2) USD→UsdCents policy recorded; no field/report change |
| #288 | Workflows W2 status mapping | Legacy outbox status mapping recorded including `resolved → Discarded` with reason; task-run mapping pending |
| #289 | Workflows W1 delivered_at_ns | Optional delivered timestamp set on Delivered, cleared on replay; tests/bindings synced |
| #290 | Farm selected fields | Owner-confirmed integer hundredths/bounded refs fields via `FarmActivityDetails`; draft-edit allowlist extended; combined wasm ≤4096 KiB |
| #292 | Remaining owner decisions | Latest OD-12/13/14/04/06/08/09/10/01/02/03 decisions and docs-only proposals recorded; no domain retired or legacy deleted |
| #293 | Traceability R6 batch lifecycle | `BatchStatus` on `Batch` default Active, owner-only `transition_batch_status`, exact transitions/terminal states, reason/evidence/replay/audit and append-only `BatchStatus` events; wasm 4085.5 KiB; R1–R5/R7 pending |
| #294 | True-cost T1 metadata | Bounded `cost_subcategory`/`affected_population`/`uncertainty_level` on ledger entries across kernel/core/Candid/bindings/tests/crosswalk; wasm 4093.2 KiB; other T1 extras deferred |
| #295 | True-cost T4 CapitalFlow fields | Optional `location_id`, `flow_type`, existing `status`, `source_record`, server-set `created_by`/`created_at_ns` with legacy defaults; date/updater/lineage deferred; storage map helpers reclaim budget to 4079.7 KiB |
| #297 | Traceability R1 batch fields | Optional bounded `crop_name`/`variety` (200 bytes), `organic` (`Option<bool>`), `expiry_date` (YYYY-MM-DD), `notes` (4096 bytes) on `BatchInput`/`Batch` with validation/replay/upgrade tests; wasm 4092.2 KiB; R2–R5/R7 pending |
| #298 | Field Collector use-gate disposition | OD-06/G4: keep Field Collector/import-layer owner scope; no core gate fields or predicate; consumer cutover/rollback prerequisites recorded; G4 closed |
| #299 | Live-provider deferral | OD-08: keep deterministic sandbox-only; live adapters/credentials/network/external effects deferred until separate owner-approved inputs; legacy adapters remain reference |
| #300 | True-cost T5 proposals | Documentation-only source inventory, legacy formula facts and owner questions for all five secondary true-cost tables; no schema/formula/port |
| #301 | Procurement/supplier comparison proposal | Documentation-only source inventory, legacy formula facts and owner questions for procurement/supplier comparison; no port/deletion |
| #302 | Solution lifecycle proposal | Documentation-only source inventory, runtime read-only boundary facts and owner questions for solution lifecycle; no port/deletion |
| #303 | Ledger refresh through #302 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #297–#302; no evidence repointed |
| #304 | Traceability R2 custody fields | Optional bounded `transfer_method`/`vehicle_id` (100 bytes) and `notes` (4096 bytes) on `Custody`/`transfer_custody` with validation/replay/upgrade tests; manifest-equivalent wasm 4095.6 KiB (0.4 KiB headroom); R3–R5/R7 pending |
| #305 | Ledger refresh through #304 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #303–#304; no evidence repointed |
| #306 | Pinned Binaryen 132 wasm-opt packaging | Checked-in pinned recipe and CI artifact path; all 8 manifest-equivalent artifacts validated; core 3624.6 KiB (471.4 KiB headroom); budget 4096 KiB unchanged; contract/endpoints/upgrade verified |
| #307 | Owner-selected first slices recorded | OD-13 T5 living-wage bounded record and OD-09 procurement/supplier comparison + solution lifecycle first slices recorded; selected candidate checks moved to port-needed; true-cost artifact refreshed; no code/schema/port/deletion or retirement |
| #308 | Ledger refresh through #307 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #305–#307; no evidence repointed |
| #309 | Living-wage benchmark core record | OD-13 T5 bounded `LivingWageBenchmark` maps 60/61, create/supersede/get/list, one active row per location, `ManageRegistry` writes/agent rejection, terminal `Active -> Superseded` reason/evidence/replay/audit/paging/tenant isolation; 192 core methods; manifest-equivalent wasm 3683.5 KiB (412.5 KiB headroom); legacy fallback/formulas reporting-only |
| #310 | Ledger refresh through #309 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #308–#309; no evidence repointed |
| #311 | Procurement supplier slice | OD-09 bounded `SupplierProfile`/`SupplierQualityAssessment`, maps 62–64, create/get/list, legacy defaults, optional supplier-filtered assessment index, `ManageRegistry`/agent rejection, replay/audit/paging/tenant isolation; 198 core methods; manifest-equivalent wasm 3779.2 KiB (316.8 KiB headroom); comparison/efficiency/bulk-savings formulas reporting-only |
| #312 | Ledger refresh through #311 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #310–#311; no evidence repointed |
| #313 | Solution lifecycle first slice | OD-09 bounded `Solution`/`SolutionLifecycleEvent`, maps 65–68, create/get/list + event record/list, typed legacy enums/defaults, per-org canonical uniqueness/supersedes validation, optional solution event-filter index, `ManageRegistry`/agent rejection, replay/audit/paging/tenant isolation; 203 core methods; manifest-equivalent wasm 3900.8 KiB (195.2 KiB headroom); graph/links/gates/operations/runtime writes deferred |
| #314 | Ledger refresh through #313 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #312–#313; no evidence repointed |
| #315 | Bio-factory records and metric scope | OD-03 owner-confirmed metadata for six `044_bio_factory_operations.sql` metrics and five minimal phased records; source-gap resolution recorded; docs-only, all owner gates remain pending |
| #316 | Bio-factory source records phase 1 | OD-03 bounded immutable `BioRecipe`/`BioFactoryBatch`/`BioInputProvenance` (maps 69–71), create/get/list, same-org validation, `ManageRegistry`/agent rejection, replay/conflict/audit/paging/tenant isolation/upgrade persistence; 212 core methods; manifest-equivalent wasm 4011.4 KiB (84.6 KiB headroom); phase 2 and formulas deferred |
| #317 | Bio-factory source records phase 2 | OD-03 bounded immutable `BioFactoryDistribution`/`BioFactoryQualityTest` (maps 72–73), create/get/list with bounded evidence refs, typed enums, same-org validation, `ManageRegistry`/agent rejection, replay/conflict/audit/paging/tenant isolation/upgrade persistence; all five records implemented; 218 core methods; manifest-equivalent wasm 4087.0 KiB (9.0 KiB headroom); formulas deferred |
| #318 | Bio-factory metric family | OD-03 six owner-confirmed formulas in `kokonut-metric` (four percent scale 2 half-even ratios with zero/above-total rejection; two count scale 0 with `MetricUnit::Count`/overflow rejection), canonical JSON/digests, Candid/meta/TS bindings, 36-case differential fixture, bio-factory PocketIC test; storage decode refactor reclaims budget; 11 implemented manifest keys (11 A / 102 B / 15 C1 / 9 C2); 218 core methods unchanged; manifest-equivalent wasm 3608.3 KiB (487.7 KiB headroom); no domain retired or legacy deleted |
| #319 | Ledger refresh through #318 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #314–#318; no evidence repointed |
| #320 | Financial resilience metric family proposal | OD-03 documentation-only candidate proposal for the six `036_financial_resilience_and_scaling.sql` metrics with source facts and owner questions; no selection, formula port or metadata invention |
| #321 | Financial resilience metric scope | OD-03 owner-selected five formulas with metadata confirmed (percent scale 2 half-even ratios with zero-denominator and above-total rejection; months scale 4 half-even runway with u64 cents and zero-burn/overflow rejection; formula-only caller-supplied aggregates; existing metric gates unchanged); `scaling_readiness_score` deferred; docs-only |
| #322 | Financial resilience metric family | OD-03 five owner-confirmed formulas in `kokonut-metric`, new `MetricUnit::Months`, canonical JSON/digests, Candid/meta/TS bindings, 49-case differential fixture, financial-resilience PocketIC test; 16 implemented manifest keys (16 A / 97 B / 15 C1 / 9 C2), 121 not_ported; 218 core methods unchanged; manifest-equivalent wasm 3638.4 KiB (457.6 KiB headroom); no domain retired or legacy deleted |
| #323 | Ledger refresh through #322 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #319–#322; no evidence repointed |
| #324 | Capital efficiency metric family proposal | OD-03 documentation-only candidate proposal for the six `037_capital_efficiency_and_utility.sql` metrics with source facts and owner questions; no selection, formula port or metadata invention |
| #325 | Demand analysis metric family proposal | OD-03 documentation-only candidate proposal for the seven `069_demand_analysis.sql` metrics with source facts and owner questions; no selection, formula port or metadata invention |
| #326 | IF efficiency metric family proposal | OD-03 documentation-only candidate proposal for the nine class C2 `092_if_efficiency_metrics.sql` metrics recording missing C2 source-record fields, schema/helper facts and owner questions; no selection, C2 closure, formula port or metadata invention |
| #327 | Ledger refresh through #326 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #323–#326; no evidence repointed |
| #328 | Holistic well-being metric family proposal | OD-03 documentation-only candidate proposal for the seven `035_holistic_wellbeing.sql` metrics with consent/public-view facts and owner questions; no selection, formula port or metadata invention |
| #329 | Model validation metric family proposal | OD-03 documentation-only candidate proposal for the two `049_model_validation.sql` metrics with schema/legacy accuracy-report conflicts and owner questions; no selection, formula port or metadata invention |
| #330 | Economic and social metric family proposal | OD-03 documentation-only candidate proposal for the two `048_economic_social_enhancement.sql` metrics with schema/legacy calculator conflicts and owner questions; no selection, formula port or metadata invention |
| #331 | Ledger refresh through #330 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #327–#330; no evidence repointed |
| #332 | Model validation metric scope | OD-03 owner-selected two formulas with metadata confirmed (unit_of_metric scale 4 half-even MAE and percent scale 2 half-even accuracy; formula-only caller-supplied fixed-point aggregates; existing metric gates unchanged); docs-only |
| #333 | Model validation metric family | OD-03 two owner-confirmed formulas in `kokonut-metric`, new `MetricUnit::UnitOfMetric`, canonical JSON/digests, Candid/meta/TS bindings, 57-case differential fixture, model-validation PocketIC test; 18 implemented manifest keys (18 A / 95 B / 15 C1 / 9 C2), 119 not_ported; 218 core methods unchanged; manifest-equivalent wasm 3650.6 KiB (445.4 KiB headroom); no domain retired or legacy deleted |
| #334 | Ledger refresh through #333 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #331–#333; no evidence repointed |
| #335 | Open-source capitalist scaling metric family proposal | OD-03 documentation-only candidate proposal for the eight `041_open_source_capitalist_scaling.sql` metrics with schema/pilot/helper facts and owner questions; no selection, formula port or metadata invention |
| #336 | Open-source capitalist scaling metric scope | OD-03 owner-selected eight formulas with metadata confirmed (new USD, USD/farm, USD/beneficiary and USD/hectare units; percent scale 4 half-even signed ROI; percent scale 2 half-even barrier resolution; months scale 4 downside runway; count scale 0 artifact reuse; fixed-point inputs with zero-denominator/overflow/barrier-bound rejection; formula-only aggregates; existing metric gates unchanged); docs-only |
| #337 | Open-source capitalist scaling metric family | OD-03 eight owner-confirmed formulas in `kokonut-metric`, new `MetricUnit::Usd`/`UsdPerFarm`/`UsdPerBeneficiary`/`UsdPerHectare`, canonical JSON/digests, Candid/meta/TS bindings, 82-case differential fixture, open-source-scaling PocketIC test; 26 implemented manifest keys (26 A / 87 B / 15 C1 / 9 C2), 111 not_ported; 218 core methods unchanged; manifest-equivalent wasm 3704.9 KiB (391.1 KiB headroom); no domain retired or legacy deleted |
| #338 | Ledger refresh through #337 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #334–#337; no evidence repointed |
| #339 | Economic and social enhancement metric scope | OD-03 owner-selected two formulas with metadata confirmed (percent scale 2 half-even signed `-100..500` training improvement; new `usd_per_acre` unit scale 2 half-even with exact legacy `2.47105` hectares-to-acres conversion; fixed-point inputs with zero/range/overflow rejection; formula-only aggregates; existing metric gates unchanged); docs-only |
| #340 | Economic and social enhancement metric family | OD-03 two owner-confirmed formulas in `kokonut-metric`, new `MetricUnit::UsdPerAcre`, canonical JSON/digests, Candid/meta/TS bindings, 95-case differential fixture, economic-and-social PocketIC test; 28 implemented manifest keys (28 A / 85 B / 15 C1 / 9 C2), 109 not_ported; 218 core methods unchanged; manifest-equivalent wasm 3719.0 KiB (377.0 KiB headroom); no domain retired or legacy deleted |
| #341 | Ledger refresh through #340 | Exact reviewed heads, squash merges and CI/Security/ICP run IDs recorded for #338–#340; no evidence repointed |
| #342 | EBF metric coverage reconciliation | Owner-approved baseline correction added four previously omitted `032_ebf_rubric.sql` keys (`ebf_carbon_sequestration_score`, `ebf_equity_community_score`, `ebf_implementation_quality_score`, `ebf_overall_score`); manifest 141 unique keys / 158 rows, classification 28 A / 89 B / 15 C1 / 9 C2, 113 not_ported; docs-only; no formula or metadata invented |
| #343 | Clean-trio and EBF metric proposals | OD-03 documentation-only proposals for configurable containers (2), grant network (2), emergency response (1) and EBF rubric family with manifest drift audit; source facts and owner questions only |
| #344 | Five non-metric domain scope proposals | Documentation-only incremental scope proposals for inventory + harvest, governance core, strategy + Delphi, analytics + reporting and supervised agents; no owner selection, port or deletion |
| #345 | Farm activity details and draft-edit UI | Frontend exposes confirmed OD-06 `FarmActivityDetails` fields and draft-only edit flow with bounded validation, reason and idempotency snapshot; frontend-only, no core/Candid change |
| #346 | Batch-one metric scope and owner decisions | OD-03 owner-selected ten keys (capital-efficiency arithmetic 5 with utility score deferred, configurable containers 2, grant network 2, emergency response 1) with confirmed metadata; OD-02 explicit batch deferral and OD-04 minimal batch posture recorded; docs-only |
| #347 | Batch-one metric families | OD-03 ten owner-confirmed formulas in `kokonut-metric`, new `MetricUnit::Ratio`, canonical JSON/digests, Candid/meta/TS bindings, 125-case differential fixture, batch-one PocketIC test; 38 implemented manifest keys (38 A / 79 B / 15 C1 / 9 C2), 103 not_ported on 141-key baseline; 218 core methods unchanged; manifest-equivalent wasm 3776.5 KiB (319.5 KiB headroom); no domain retired or legacy deleted |
| #349 | OD-03 owner-selected seven keys (demand-simple 4, well-being arithmetic/count 3) with confirmed metadata; complex demand 3 and four qualitative well-being scores deferred; docs-only |
| #350 | Documentation-only role/permission to ICP capability mappings for inventory + harvest, traceability, true cost, analytics + reporting, workflows + providers, governance + strategy and supervised agents; no owner selection or code/schema/Candid change |
| #351 | Documentation-only OD-04 reporting/consumer mappings for nine domains plus batch-two owner disposition gap-register sync; minimal posture preserved; no existing retirement or shared aggregate document edited |
| #352 | Documentation-only OD-03 candidate proposals for commons liberation, GNH, regenerative outcomes and Kokonut commons governance; source facts, decision callouts, seven owner questions each and non-claims; no owner selection or metadata confirmed |
| #353 | Documentation-only OD-03 proposals for ecological modeling v1/v2, remaining gaps, gap closures and organic/tree/financial; 15 C1 source-governance keys and G3 20 calculator modules / 221 helper disposition questions; no metadata selection |
| #354 | Documentation-only true-cost T5 owner decision packet for four remaining tables and Forms vocabulary write-authority proposal; options, questions and non-claims only; no option selected |
| #355 | OD-03 seven owner-confirmed formulas in `kokonut-metric`, new `MetricUnit::Tonnes`/`Hours`, canonical JSON/digests, Candid/meta/TS bindings, 146-case differential fixture, batch-two PocketIC test; 45 implemented manifest keys (45 A / 72 B / 15 C1 / 9 C2), 96 not_ported on 141-key baseline; 218 core methods unchanged; manifest-equivalent wasm 3817.3 KiB (278.7 KiB headroom); no domain retired or legacy deleted |
| #357 | OD-03 owner-selected seven numeric Kokonut commons governance keys (five count pass-through keys and two percentage keys) with confirmed metadata; `community_veto_enabled` deferred pending value-model/unit and per-policy-vs-aggregate decisions; docs-only |
| #358 | Applied recorded OD-01, OD-02, OD-04 and OD-08 owner dispositions to the retirement gap registers and owner-decision narratives for nine domains; gap statuses, blocking flags, domain statuses and owner decisions kept unchanged; docs-only |
| #359 | OD-03 seven owner-confirmed formulas in `kokonut-metric`, canonical JSON/digests, Candid/meta/TS bindings, 162-case differential fixture, batch-three PocketIC test; 52 implemented manifest keys (52 A / 65 B / 15 C1 / 9 C2), 89 not_ported on 141-key baseline; 218 core methods unchanged; Metrics OD-01/OD-02/OD-04 gap-register notes recorded; manifest-equivalent wasm 3853.8 KiB (242.2 KiB headroom); no domain retired or legacy deleted |
| #361 | OD-03 owner-selected six numeric commons liberation keys (operator_time_reclaimed_hours, field_reporting_burden_reduction_pct, aligned_capital_share_pct, extractive_capital_risk_count, governance_representation_coverage_pct, land_stewardship_commitment_count) with confirmed metadata; pseudonymous_participation_enabled and landlord_dependency_risk_level deferred; docs-only |
| #362 | Bounded OD-13 T5 WorkerSafetyObservation core record with storage map 74, create/forward-only status update/get/list, ManageRegistry/ReadRegistry and agent rejection, replay/audit/paging/tenant isolation, PocketIC worker-safety tests and crosswalk/evidence docs; 222 core methods; manifest-equivalent wasm 3907.3 KiB (188.7 KiB headroom); no domain retired or legacy deleted |
| #363 | OD-03 six owner-confirmed commons-liberation formulas in `kokonut-metric`, canonical JSON/digests, Candid/meta/TS bindings, 180-case differential fixture, batch-four PocketIC test; 58 implemented manifest keys (58 A / 59 B / 15 C1 / 9 C2), 83 not_ported on 141-key baseline; 222 core methods unchanged; manifest-equivalent wasm 3938.3 KiB (157.7 KiB headroom); no domain retired or legacy deleted |
| #365 | OD-03 owner-selected eight EBF rubric scorecard keys (`ebf_air_quality_score`, `ebf_water_management_score`, `ebf_soil_health_score`, `ebf_biodiversity_score`, `ebf_carbon_sequestration_score`, `ebf_equity_community_score`, `ebf_implementation_quality_score`, `ebf_overall_score`) with confirmed metadata (new `score_0_10` unit scale 1; stored-score pass-through; no recomputation, averaging, rubric-band lookup or raw-input normalization); docs-only |
| #366 | Bounded OD-13 T5 `MaterialityAssessment` core record with storage map 75, create/publish/get/list, derived priority High/Medium/Low, `Draft` -> `Published` terminal publish transition with bounded reason/evidence, `ManageRegistry`/`ReadRegistry` and agent rejection, replay/conflict/audit/paging/tenant isolation, PocketIC materiality tests and crosswalk/evidence docs; 226 core methods; manifest-equivalent wasm 3997.7 KiB (98.3 KiB headroom); no domain retired or legacy deleted |
| #367 | OD-03 eight owner-confirmed EBF rubric formulas in `kokonut-metric`, new `MetricUnit::Score0To10`, canonical JSON/digests, Candid/meta/TS bindings, 196-case differential fixture, batch-five PocketIC test; 66 implemented manifest keys (66 A / 51 B / 15 C1 / 9 C2), 75 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4018.8 KiB (77.2 KiB headroom); no domain retired or legacy deleted |
| #369 | OD-03 owner-selected six remaining `score_0_10` keys (`benefit_distribution_transparency`, `community_trust_signal`, `operator_capability_score`, `worker_safety_signal`, `scaling_readiness_score`, `capital_provider_utility_score`) with confirmed metadata (reuse `score_0_10` unit scale 1; stored-score pass-through; no recomputation, averaging, weights or normalization); docs-only |
| #370 | OD-03 six owner-confirmed `score_0_10` formulas in `kokonut-metric` (reuse existing `MetricUnit::Score0To10`, canonical JSON/digests, Candid/meta/TS bindings, 208-case differential fixture, batch-six PocketIC test); 72 implemented manifest keys (72 A / 45 B / 15 C1 / 9 C2), 69 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4032.5 KiB (63.5 KiB headroom); no domain retired or legacy deleted |
| #372 | OD-03 owner-selected seven GNH alignment/inclusion keys (`gnh_alignment_score`, `foundational_wellbeing_score`, `peace_and_safety_signal`, `cultural_preservation_activity_count`, `local_language_access_coverage_pct`, `renewable_energy_share_pct`, `vulnerable_group_access_coverage_pct`) with confirmed metadata (three `Score0To10` scale 1 stored-score pass-throughs, one `Count` scale 0 pass-through, three `Percent` scale 2 half-even ratios); `fossil_energy_displacement_estimate` deferred pending `tCO2e` unit/factor metadata; docs-only |
| #373 | OD-03 seven owner-confirmed GNH formulas in `kokonut-metric` (reuse existing `Score0To10`/`Count`/`Percent` units, canonical JSON/digests, Candid/meta/TS bindings, 222-case differential fixture, batch-seven PocketIC test); 79 implemented manifest keys (79 A / 38 B / 15 C1 / 9 C2), 62 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4062.0 KiB (34.0 KiB headroom); no domain retired or legacy deleted |
| #375 | OD-03 owner-selected five regenerative outcomes keys (`tree_survival_rate_pct`, `community_governance_participation_pct`, `adaptive_stewardship_action_completion_pct`, `replication_readiness_score`, `hectares_restored`) with confirmed metadata (three `Percent` scale 2 half-even ratios, one `Score0To10` scale 1 stored-score pass-through, new `Hectares` scale 4 stored-area pass-through); `species_diversity_delta` and `soil_carbon_delta_t_ha` deferred pending metadata; docs-only |
| #376 | OD-03 five owner-confirmed regenerative outcomes formulas in `kokonut-metric` (new `MetricUnit::Hectares`, reuse `Percent`/`Score0To10`, canonical JSON/digests, Candid/meta/TS bindings, 232-case differential fixture, batch-eight PocketIC test); 84 implemented manifest keys (84 A / 33 B / 15 C1 / 9 C2), 57 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4091.6 KiB (4.4 KiB headroom); no domain retired or legacy deleted |
| #378 | Owner-approved core Wasm budget increase from 4096 KiB to 5120 KiB (5,242,880 bytes) after batch-eight measured 4091.6 KiB (4.4 KiB headroom); updated default contract gate and active docs and recorded official ICP Wasm/upload limits in `AGENTS.md`; packaging recipe/shrink/runtime unchanged; no domain retired or legacy deleted |
| #379 | OD-03 owner-selected four ecological modeling keys (`ecological_interaction_count`, `trophic_balance_index`, `energy_flow_efficiency_pct`, `population_stability_index`) with confirmed metadata (Count scale 0 pass-through, Ratio scale 4 half-even, Percent scale 2 half-even average, new `Index` scale 4 half-even); docs-only |
| #380 | OD-03 four owner-confirmed ecological modeling formulas in `kokonut-metric` (new `MetricUnit::Index`, reuse `Count`/`Ratio`/`Percent`, canonical JSON/digests, Candid/meta/TS bindings, 240-case differential fixture, batch-nine PocketIC test); 88 implemented manifest keys (88 A / 29 B / 15 C1 / 9 C2), 53 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4114.8 KiB (1005.2 KiB headroom under 5120 KiB); no domain retired or legacy deleted |
| #382 | OD-03 owner-selected four ecological modeling v2 keys (`pest_outbreak_probability`, `biocontrol_effectiveness_pct`, `labor_efficiency_kg_per_hour`, `resource_intensity_index`) with confirmed metadata (two Percent scale 2 half-even averages, new `kg_per_hour` scale 4 half-even, existing `Index` scale 4 half-even); docs-only |
| #383 | OD-03 four owner-confirmed ecological modeling v2 formulas in `kokonut-metric` (new `MetricUnit::KilogramsPerHour`, reuse `Percent`/`Index`, canonical JSON/digests, Candid/meta/TS bindings, 248-case differential fixture, batch-ten PocketIC test); 92 implemented manifest keys (92 A / 25 B / 15 C1 / 9 C2), 49 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4139.6 KiB (980.4 KiB headroom under 5120 KiB), SHA-256 `40ef802cdc97a4a78efb3e03d5cac31681984049bcda385fe1dcb48bf2640122`; no domain retired or legacy deleted |
| #384 | Test-only authlib 1.10.0 compatibility for the legacy Gateway OIDC nonce rejection contract: accept direct `InvalidClaimError` or wrapped `OAuthError` (`InvalidIDTokenError`); no production behavior/dependency constraint changed; unblocked required integration-ci after fresh resolution installed authlib 1.10.0; all checks passed |
| #386 | Owner-approved scoped pip-audit exception for unfixed Pillow advisory CVE-2026-137940 / GHSA-rr9w-vmjp-9cg9 (`--ignore-vuln` only in source-checks), documented in `docs/ci.md` with removal condition and covered by workflow contract test; requirements/runtime unchanged; all checks passed |
| #387 | OD-03 owner-selected three gap closure keys (`yield_delta_kg`, `species_richness_per_ha`, `rainfall_irrigation_delta_mm`) with confirmed metadata (new `kg` scale 4 signed difference, new `species_per_ha` scale 2 half-even ratio, new `mm` scale 2 signed difference); docs-only |
| #388 | OD-03 three owner-confirmed gap closure formulas in `kokonut-metric` (new `MetricUnit::Kilograms`/`SpeciesPerHectare`/`Millimetres`, canonical JSON/digests, Candid/meta/TS bindings, 258-case differential fixture, batch-eleven PocketIC test); 95 implemented manifest keys (95 A / 22 B / 15 C1 / 9 C2), 46 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4158.2 KiB (961.8 KiB headroom under 5120 KiB), SHA-256 `52900da74fe7f0aa7f017f53d8134eafe5e1b3228bf09838e37d06af065ecb02`; no domain retired or legacy deleted |
| #390 | OD-03 owner-selected six remaining gaps keys (`leaf_litter_rate_kg_per_day`, `feed_conversion_ratio`, `decomposition_rate_pct_per_day`, `predation_rate_per_day`, `token_rewards_per_epoch`, `reward_calibration_score`) with confirmed metadata (new `kg_per_day` scale 4 half-even average, existing `ratio` scale 4 half-even, new `percentage_per_day` scale 2 half-even average, new `events_per_day` scale 4 half-even, new `token_amount` scale 8 pass-through, new `score_0_1` scale 4 pass-through); docs-only |
| #391 | OD-03 six owner-confirmed remaining gaps formulas in `kokonut-metric` (new `MetricUnit::KilogramsPerDay`/`PercentPerDay`/`EventsPerDay`/`TokenAmount`/`Score0To1`, reuse `Ratio`, canonical JSON/digests, Candid/meta/TS bindings, 276-case differential fixture, batch-twelve PocketIC test); 101 implemented manifest keys (101 A / 16 B / 15 C1 / 9 C2), 40 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4194.7 KiB (925.3 KiB headroom under 5120 KiB), SHA-256 `4c7a78812051d209919f998a40165f4ad2a7f021e75a747c384ac3566f9668b2`; no domain retired or legacy deleted |
| #393 | OD-03 owner-selected three clean organic/tree/financial keys (`organic_input_compliance_pct`, `tree_density_per_ha`, `discount_rate_pct`) with confirmed metadata (Percent scale 2 half-even ratio, new `trees_per_hectare` scale 2 half-even ratio, Percent scale 4 pass-through bounded 0 < value <= 50); docs-only |
| #394 | OD-03 three owner-confirmed organic/tree/financial formulas in `kokonut-metric` (new `MetricUnit::TreesPerHectare`, reuse `Percent`, canonical JSON/digests, Candid/meta/TS bindings, 287-case differential fixture, batch-thirteen PocketIC test); 104 implemented manifest keys (104 A / 13 B / 15 C1 / 9 C2), 37 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4212.3 KiB (907.7 KiB headroom under 5120 KiB), SHA-256 `5bf6a8eeaf12cb81bcb8278032603a24a44762eeaf8bbecc0dc949f7c797db4d`; no domain retired or legacy deleted |
| #396 | OD-03 owner-selected seven IF efficiency keys (`water_use_efficiency_kg_m3`, `energy_use_efficiency_kg_kwh`, `fertilizer_use_efficiency_kg_kg`, `pesticide_intensity_kg_ha`, `nutrient_use_efficiency_pct`, `biological_control_pct`, `chemical_use_reduction_pct`) with confirmed metadata (new exact legacy units `kg/m³`/`kg/kWh`/`kg/kg`/`kg/ha` scale 4 half-even and Percent scale 2 half-even ratios); docs-only |
| #397 | OD-03 seven owner-confirmed IF efficiency formulas in `kokonut-metric` (new `MetricUnit::KilogramsPerCubicMetre`/`KilogramsPerKilowattHour`/`KilogramsPerKilogram`/`KilogramsPerHectare`, reuse `Percent`, signed half-even chemical reduction, canonical JSON/digests, Candid/meta/TS bindings, 304-case differential fixture, batch-fourteen PocketIC test); 111 implemented manifest keys (111 A / 13 B / 15 C1 / 2 C2), 30 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4256.5 KiB (863.5 KiB headroom under 5120 KiB), SHA-256 `0d5a9ad23733302db5ddcaf47a29feb58d7d31d0e3758364a81054f6599ecbcc`; no domain retired or legacy deleted |
| #399 | OD-03 owner-selected three demand-analysis leftover keys (`buyer_pipeline_value`, `demand_seasonality_index`, `buyer_diversification_score`) with confirmed metadata (existing `USD` scale 2 pass-through, existing `ratio` scale 4 half-even max/min, new `score` scale 2 difference); docs-only |
| #400 | Bound Binaryen 132 full inlining with `--inline-max-combined-binary-size=50000` in both recipe and PocketIC script after core function complexity reached 1,004,100 over the ICP 1,000,000 limit; capped largest function 53,402 wasm-opt ops (115,467 bytes); packaging tests and full local PocketIC gate passed; pinned Binaryen, features, contract/runtime behavior unchanged |
| #401 | OD-03 three owner-confirmed demand-analysis leftover formulas in `kokonut-metric` (new `MetricUnit::Score0To100`, reuse `Usd`/`Ratio`, canonical JSON/digests, Candid/meta/TS bindings, 313-case differential fixture, batch-fifteen PocketIC test); 114 implemented manifest keys (114 A / 10 B / 15 C1 / 2 C2), 27 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4277.6 KiB (842.4 KiB headroom under 5120 KiB), SHA-256 `0d0711e978b55552bb9a1b77963bffd28f92b1cf4d5e8c13f0d9dd8456ae2755`; no domain retired or legacy deleted |
| #403 | OD-03 owner-selected ten legacy 000 currency keys (`crop_revenue`, `net_crop_revenue`, `direct_crop_cost`, `allocated_shared_cost`, `crop_noi`, `baseline_revenue`, `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost`, `value_flowed`) with confirmed metadata (existing `USD` scale 2 pass-through of u64 aggregate cents, signed i64 baseline pass-through, checked signed `net_crop_revenue`/`crop_noi` differences); docs-only; `wallet_retention` deferred pending count-versus-rate semantics |
| #404 | OD-03 ten owner-confirmed legacy 000 currency formulas in `kokonut-metric` (reuse `Usd` scale 2, canonical JSON/digests, Candid/meta/TS bindings, 337-case differential fixture, batch-sixteen PocketIC test); 124 implemented manifest keys (124 A / 10 B / 5 C1 / 2 C2), 17 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4317.9 KiB (802.1 KiB headroom under 5120 KiB), SHA-256 `91c10cab0b04ec6b5cabc9def96ada98cfb8e28187981b73915c3a29d7ad5d20`; no domain retired or legacy deleted |
| #406 | OD-03 owner-selected four legacy 000 non-currency keys (`digital_lego_usage`, `biodiversity_delta`, `attestation_coverage`, `operating_margin_pct`) with confirmed metadata (existing `count` scale 0 pass-through/difference and `percent` scale 2 half-even bounded ratios); docs-only; `wallet_retention` deferred pending count-versus-rate semantics |
| #407 | OD-03 four owner-confirmed legacy 000 non-currency formulas in `kokonut-metric` (reuse `Count`/`Percent`, canonical JSON/digests, Candid/meta/TS bindings, 356-case differential fixture, batch-seventeen PocketIC test); 128 implemented manifest keys (128 A / 10 B / 1 C1 / 2 C2), 13 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4339.7 KiB (780.3 KiB headroom under 5120 KiB), SHA-256 `16fc6559d25f41ac3efb175360c34bdc97d6e888c92d1fd92a9bcf7f54709324`; no domain retired or legacy deleted |
| #409 | OD-03 owner-selected three financial enhancements keys (`irr_pct`, `npv_usd`, `modified_irr_pct`) with confirmed metadata (bounded 2..=6 period signed USD-cent cash-flow vectors, exact rational rounding, existing `USD` scale 2 and `percent` scale 4); docs-only; `organic_readiness_score` remains deferred pending metadata |
| #410 | OD-03 three owner-confirmed financial enhancement formulas in `kokonut-metric` (bounded exact rational NPV/IRR/MIRR, reuse `Usd`/`Percent`, canonical JSON/digests, Candid/meta/TS bindings, 373-case differential fixture, batch-eighteen PocketIC test); 131 implemented manifest keys (131 A / 7 B / 1 C1 / 2 C2), 10 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4403.2 KiB (716.8 KiB headroom under 5120 KiB), SHA-256 `a6896765142f682da9bf44273927ff945c8d85990209ffaf3c20652a02b72334`; pinned exact-rational `num-bigint`/`num-traits` dependency edge; no domain retired or legacy deleted |
| #412 | OD-03 owner-selected four deferred keys (`soil_carbon_delta_t_ha`, `species_diversity_delta`, `land_productivity_usd_ha`, `ipm_compliance_score`) with confirmed metadata (existing `tonnes_per_ha`/`USD/hectare`/`score` units plus new `delta` scale 4; count-delta resolution and equal-weight IPM average); docs-only; Shannon alternative and remaining 6 keys pending |
| #413 | OD-03 four owner-confirmed regenerative/IF deferred formulas in `kokonut-metric` (new `MetricUnit::Delta`, reuse `TonnesPerHectare`/`UsdPerHectare`/`Score0To100`, canonical JSON/digests, Candid/meta/TS bindings, 388-case differential fixture, batch-nineteen PocketIC test); 135 implemented manifest keys (135 A / 5 B / 1 C1 / 0 C2), 6 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4425.0 KiB (695.0 KiB headroom under 5120 KiB), SHA-256 `3ac2bb64df5b51bf7f1a8f23590b1c7bdee8f56e1bd121d5d02fa222aa464e51`; no domain retired or legacy deleted |
| #415 | OD-03 owner-selected four deferred keys (`community_veto_enabled`, `pseudonymous_participation_enabled`, `landlord_dependency_risk_level`, `fossil_energy_displacement_estimate`) with confirmed metadata (new `boolean`/`risk_level` scale 0 and `tCO2e` scale 6 contracts); docs-only; remaining 2 keys pending |
| #416 | OD-03 four owner-confirmed governance/risk/tCO2e formulas in `kokonut-metric` (new `Boolean`/`RiskLevel`/`TonnesCo2Equivalent`, canonical JSON/digests, Candid/meta/TS bindings, 402-case differential fixture, batch-twenty PocketIC test); 139 implemented manifest keys (139 A / 1 B / 1 C1 / 0 C2), 2 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4448.6 KiB (671.4 KiB headroom under 5120 KiB), SHA-256 `58ed682fed132e3005bb7f6fc9bbda497564ba3a1527a6d394493e0749f8c019`; no domain retired or legacy deleted |
| #418 | OD-03 owner-selected final two keys (`organic_readiness_score`, `wallet_retention`) with confirmed metadata (existing `score` scale 2 stored-score pass-through and `percent` scale 2 half-even ratio); docs-only; all 141 keys selected pending implementation |
| #419 | OD-03 two owner-confirmed final formulas in `kokonut-metric` (existing `Score0To100`/`Percent`, canonical JSON/digests, Candid/meta/TS bindings, 410-case differential fixture, batch-twenty-one PocketIC test); 141 implemented manifest keys (141 A / 0 B / 0 C1 / 0 C2), 0 not_ported on 141-key baseline; 226 core methods unchanged; manifest-equivalent wasm 4459.4 KiB (660.6 KiB headroom under 5120 KiB), SHA-256 `03a01bb70ddeb9e91507090fefec9246dcde54e9d9ed5de81946f68f9dbdbc18`; no domain retired or legacy deleted |
| #421 | Phase 8 owner-approved plan: domain closure and retirement readiness; owner decisions (Metrics legacy calculator/helpers reference-only no deletion; residual G2 unknowns non-blocking for formula implementation; True cost LCA/GRI next); per-slice gates and tracking; docs-only |
| #422 | Metrics Wave 0 closure: G1 closed (#419/#420 evidence), G2 residual source-field unknowns owner-disposed non-blocking for formula implementation, G3 20 legacy calculator modules + 221 ad hoc helpers reference-only/no deletion/no automatic canonical mapping, G4 reporting/export and G5 browser gate remain open; owner packet/plan/retirement scope updated; docs-only |
| #423 | True cost T5 owner selections: LCA assessment Option A bounded core LcaAssessment contract and GRI indicator Option B reporting-only/deferred; T5 owner packet, T5/T6 disposition, retirement evidence, OD-13 owner packet, Phase 8 Wave 1 and cutover matrix updated; docs-only |
| #424 | OD-13 T5 bounded LcaAssessment core record on storage map 76 (create/update_status/get/list, strict adjacent Draft->Verified->Published, ManageRegistry/ReadRegistry, agent rejection, replay/conflict/audit/paging/tenant isolation, Candid/meta/TS bindings, true-cost crosswalk and LCA PocketIC tests); 230 core methods; manifest-equivalent wasm 4521.9 KiB (598.1 KiB headroom under 5120 KiB), SHA-256 `904ae4abd14c7c2f825618f88ac8083b637f0f693205105c30dc32ff808c122a`; GRI reporting-only/deferred; no domain retired or legacy deleted |
| #426 | OD-14 owner selections: Traceability R3 quality measurements, R4 non-chain certificate metadata and R5 provenance mapping + location_name contracts; R7 reporting/consumer scope deferred; four scope/disposition docs, proposal/evidence/OD-14/plan/cutover updated; docs-only |
| #427 | OD-14 Traceability R3 bounded quality measurement fields via `QualityMeasurementsInput`/`Quality` and `record_quality` (bounds, replay/conflict, audit, paging, tenant isolation, binding sync, crosswalk/docs/PocketIC test); 230 core methods; Wasm 4539.5 KiB (580.5 KiB headroom), SHA-256 `9c0dddbb23790ebd1a0a381b31c359116eef06b41cafdda27168ee2d103931b7`; no domain retired or legacy deleted |
| #428 | OD-14 Traceability R4 bounded non-chain `Certificate` metadata (scope/scope_areas/notes, document_url→evidence_refs, binding sync, crosswalk/docs/PocketIC test); 230 core methods; Wasm 4543.4 KiB (576.6 KiB headroom), SHA-256 `e41d96d22714b8d85c2d33b4f1f031c4be513d3780a39eca6782e169fa1b41d9`; chain/status deferred; no domain retired or legacy deleted |
| #429 | OD-14 Traceability R5 provenance mapping + optional `ProvenanceLink.location_name` (add_provenance_link, binding sync, crosswalk/docs/PocketIC test); 230 core methods; Wasm 4544.4 KiB (575.6 KiB headroom), SHA-256 `72427822a4b967cdc10737c7da3d6e3b5bacfedc4a6dbf4c43de2705d0224562`; R7 reporting/consumer deferred; no domain retired or legacy deleted |
| #431 | OD-07 owner selections: IH1 bounded inventory item attributes, IH2 harvest notes/evidence_hashes, IH3 bounded HarvestHandlingRecord contract (storage map 77), IH4 mapping-only disposition, IH5 reporting/consumer deferred under OD-04 and IH6 Orca browser gate open under OD-02; three contract docs, incremental proposal, role mapping, retirement evidence, owner packet, Phase 8 plan and cutover matrix updated; docs-only |
| #432 | OD-07 IH1 bounded inventory item attributes via `InventoryItemType`/`supplier`/`storage_location`/`notes` (bounds, replay/isolation, binding sync, docs/PocketIC test); 230 core methods; manifest-equivalent wasm 4554.7 KiB (565.3 KiB headroom under 5120 KiB), SHA-256 `bd1c5f8586b86e1a3b7d717176d190d24f0e9c140684cf15e3e75ab0b0daea79`; no domain retired or legacy deleted |
| #433 | OD-07 IH2 bounded harvest `notes` (4096 bytes) and `evidence_hashes` (max 32 refs × 1–120 bytes) on `HarvestInput`/`Harvest` via `record_harvest` (bounds, replay/isolation, binding sync, docs/PocketIC test); 230 core methods; manifest-equivalent wasm 4557.6 KiB (562.4 KiB headroom under 5120 KiB), SHA-256 `e7a0de20887476b9408a4ba4685a27395c6bd7b4583756c460bafc7c1b4bb4e4`; loss-value/currency/source raw deferred; no domain retired or legacy deleted |
| #434 | OD-07 IH3 bounded `HarvestHandlingRecord` on storage map 77 (closed `HarvestHandlingType`/`HarvestContaminationRisk`, bounded fields/handling date/evidence refs, `create_harvest_handling_record`/`get_harvest_handling_record`/`list_harvest_handling_records`, ManageRegistry/ReadRegistry, agent rejection, replay/conflict/audit/paging/tenant isolation, binding sync, docs/PocketIC test); 233 core methods; manifest-equivalent wasm 4615.9 KiB (504.1 KiB headroom under 5120 KiB), SHA-256 `f27c175f4d1fae7a5db6c5811b41a74566b3cda63a9841a725ddd0e45420dd61`; adjacent organic certification workflows/formulas/reporting deferred; no domain retired or legacy deleted |
| #436 | OD-12 W5 mapping-only disposition (docs-only): legacy Gateway scheduler/outbox global operator scopes and worker/operator DB logins map to existing caller-derived owner/member `ReadGovernance`/`ManageGovernance`; `worker_id`/`lease_owner` are data fields mapping only to bounded `Lease.owner` with no identity/authority semantics; no standalone external worker identity, DB-login role, per-location grant or role-template model; per-attempt history, worker logs/heartbeat and operator-audit prior counters/payload hashes deferred; W3/W4/W6, OD-08 live providers and consumer cutover remain deferred/owner-gated; no domain retired or legacy deleted |
| #438 | OD-12 W4 explicit deferral (docs-only): legacy `scheduled_task` definition/state fields (`module_path`, `cron_expression`, `priority`, `timeout_seconds`, `max_retries`, `retry_delay_seconds`, `depends_on`, `is_enabled`, `last_run_at`, `last_duration_ms`, `consecutive_failures`, `command_args`, `allow_overlap`, `dependency_mode`, `run_window_at`, `retry_attempt`, `retry_at`) deferred; bounded due-at `WorkflowRun` schedules and fixed retry policy retained; no cron/dependency/overlap/window engine, arbitrary command args, enable/disable toggle, core field/method, schema/Candid or migration change; W3 completion metadata, W6 observability/reporting and consumer cutover remain deferred/owner-gated; no domain retired or legacy deleted |
| #440 | OD-12 W6 explicit deferral (docs-only): legacy lease-age/retry/dead-letter/provider observability metrics, reports and dashboards (`dashboards/directus/workflow-health.json`, recorded `dashboards/metabase/*` joins, worker/OpenAPI inventories) remain legacy reference under OD-04; no telemetry pipeline, metric/dashboard mapping, monitoring deployment, retention/TTL change or reporting parity; G6 Orca gate open; future W6 selection requires separate owner-approved PR naming exact metrics/dashboards/boundary and OD-04 policy; no code/schema/Candid/Wasm change, no domain retired or legacy deleted |
| #442 | Supervised agents SA3 mapping-only disposition (docs-only): legacy location-scoped `ai_summary:draft`/`ai_summary:review` routes map to existing controller-registered agent principal + owner-granted delegation and `ReadGovernance`/`ReviewGovernance` human review; signed worker source identities/readers, `worker_principal`/`worker_credential`/`worker_scope_grant` contexts, worker CLI receipt-gated writes and worker task attribution/request/result receipts map to no ICP identity/capability and remain legacy reference; no standalone worker identity model/credentials/role template/location grant; worker receipts/attempt history deferred; G2 partially-decided with consumer cutover open; G1/G3/G4/G5 open/deferred; no code/schema/Candid/Wasm change, no domain retired or legacy deleted |
| #444 | Supervised agents SA5 explicit deferral under OD-04 (docs-only): legacy provenance/attribution inventories, provenance outputs (CIDS views/worker, AI-summary, EBF evidence-gap, Delphi aggregate), worker observability, Directus/Metabase dashboards and reports remain legacy reference; core AgentAction/bounded AgentProvenance/audit bounded functional evidence only; no telemetry pipeline, field/source-digest mapping, populated-output parity, dashboard/report migration, retention/TTL change, raw source/participant rows, external log export or binary/R2/object write; G4 deferred-owner-decision; G2 partially-decided, G1/G3/G5 open/deferred; no code/schema/Candid/Wasm change, no domain retired or legacy deleted |
| #446 | Supervised agents SA6 consumer/browser mapping-only disposition (docs-only): consumer inventory and rollback checkpoints mapped for Control Plane `/ops/agents`, legacy runtime/workers/schemas, Gateway/operator routes/scopes, Directus/Metabase, docs/provenance inventories, candidate tests and provenance outputs; all legacy consumers remain legacy reference/owner-gated under rollback checkpoint; rendered `/ops/agents` tests functional UI evidence only; G5 signed-in Orca gate remains open under OD-02; no browser acceptance, consumer cutover/migration/deletion or domain retirement; no code/schema/Candid/Wasm change |
| #448 | Supervised agents SA1 explicit deferral (docs-only): legacy domain agent modules/framework, manifest metadata, task registry/TASK_CATALOGUE entries and worker profiles remain legacy reference/deferred; core retains only three closed capabilities/actions and bounded manifest; no new capability/action/manifest field/task/worker profile/live model/provider, no auto dispatch, schema/Candid/Wasm/migration/cutover/deletion/retirement; G1 deferred-owner-decision; G2 partially-decided, G4 deferred-owner-decision; G3/SA4 and G5 open; no domain retired or legacy deleted |
| #450 | Supervised agents SA4 mapping/disposition (docs-only): legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF cap/set_agent_context/assert_agent_safety triggers/source-reader policies/Directus roles/write-boundary inventory remain legacy reference/deferred; core closed capabilities/actions, human ReviewGovernance review, registered-agent denial and no autonomous verify/publish/attest/approve/spend/elevate unchanged; no new safety policy/threshold/trigger/role/DB privilege/test ported; G3 deferred-owner-decision; G1/G3/G4 deferred-owner-decision, G2 partially-decided, G5 open, SA2 fields open; no code/schema/Candid/Wasm change, no domain retired or legacy deleted |
| #452 | Supervised agents SA2 explicit deferral (docs-only): legacy task/AI-summary/source-reference/source_scope/model_version/confidence/content hash-length-CID/worker-run-request-receipt/structured-result-raw-result-replay-payload/task risk-writes-high-risk-legacy lifecycle metadata remain legacy reference/deferred; core AgentTask/AgentProvenance/AgentAction keep existing bounded fields/digests/statuses/closed actions; no new field/type/bound/digest/source view/payload/JSON/raw row or schema/Candid/Wasm/code/migration change; G1/G3/G4 deferred-owner-decision, G2 partially-decided, G5 open; SA1–SA6 dispositions recorded; no domain retired or legacy deleted |

The 30 candidate acceptance checks are mapped in
[candidate-acceptance-check-mapping.md](retirement/candidate-acceptance-check-mapping.md);
port-needed and owner-decision rows remain open work, and no legacy script is
deleted by the mapping.

## 3. Consumer cutover runbook (owner-run)

Execute only after the owner records a domain `proceed` decision and supplies
the canonical source/import/rollback/canary inputs. No step below is authorized
by evidence-collection PRs.

### Preconditions

- Exact source head, merge commit, CI/Security/ICP run IDs, and closed or
  owner-dispositioned domain gap register.
- Authoritative source version, checksum, record counts, mapping, dry-run
  accepted/rejected/conflict counts, independent import approval, target
  reconciliation and rollback/tombstone results; real data requires separate
  owner authorization.
- Reviewed consumer inventory with every legacy route/worker/job/hook/dashboard/
  export path dispositioned.
- Owner-selected canary identity/location, backup checkpoint, rollback window,
  incident owner/communication path, and observed rehearsal facts (no invented
  RPO/RTO or thresholds).
- Independent security/domain/operational review and owner production inputs
  when production is involved.

### Cutover steps

1. Owner freezes authoritative writes for the selected domain and announces the
   rollback window.
2. Capture the pre-cutover checkpoint: ICP stable snapshot/module/Candid/frontend
   asset hashes, candidate PostgreSQL/Coolify checkpoint, source version and
   migration ledger, outbox/dead-letter/export state and secret recovery
   references.
3. Disable or redirect legacy authoritative writers from the approved consumer
   inventory. Verify no permanent dual-write or hidden authority switch.
4. Run the owner-approved bounded import/dry-run/reconciliation. Conflicts
   reject or require reconciliation; they are never hidden.
5. Verify ICP domain reads/writes, paging, audit, cross-tenant denial, public
   consent/projection gates and observability; compare bounded reports/exports
   against the accepted source lineage.
6. Record owner acceptance and actual observed results. Only then can
   post-acceptance cleanup PRs remove legacy components whose rollback/CI/docs
   dependencies are gone.

### Rollback steps

1. Owner stops writes/cutover traffic through approved route/identity controls.
2. Preserve current state, logs, receipts and audit evidence before reversal.
3. Restore the prior module/stable snapshot or redirect clients to the legacy
   checkpoint chosen by the owner.
4. Reconcile in-flight imports, outbox/dead letters, provider operations and
   chain reads before re-enabling writes; no duplicate effects or private data
   exposure.
5. Verify no legacy/ICP divergence and obtain independent human review of the
   reconciliation. Record cause, data delta, decision and follow-up PR; do not
   claim rollback success without owner verification.

Existing disposable rehearsal evidence and owner-gated canary/rollback details
are in [phase-7-canary-recovery.md](phase-7-canary-recovery.md) and
[domain-retirement.md](domain-retirement.md); they are not production
backup or acceptance evidence. Owner-run evidence and independent review
templates are in
[production-readiness-evidence.md](production-readiness-evidence.md).

## 4. No-legacy-writer checklist

- [ ] Owner records domain `proceed` and retirement/cutover authorization.
- [ ] Domain evidence document is evidence-ready with no unresolved `Blocking:
      yes` gap or an explicit owner disposition for each gap.
- [ ] Exact-commit evidence ledger row updated without repointing run IDs.
- [ ] Every consumer inventory row is migrated/redirected/retained as reference
      or explicitly owner-dispositioned.
- [ ] Legacy authoritative writers are disabled/redirected; no dual-write or
      hidden authority switch.
- [ ] Real-source mapping/import/dry-run/reconciliation/rollback evidence is
      owner-approved; no private data/secrets enter the repository.
- [ ] Backup/restore rehearsal, canary/abort/rollback window, monitoring and
      incident ownership inputs are owner-recorded with observed facts only.
- [ ] Independent security, domain and operational review is complete.
- [ ] Public projection consent/verification/evidence-maturity gates pass where
      applicable; no private leakage.
- [ ] Post-acceptance cleanup PR(s) are linked and preserve historical
      migrations, evidence and rollback references.

## 5. Legacy cleanup dependency graph

```text
Evidence docs (merged)
  -> focused gap-fix PRs (domain gap registers; one concern per PR)
  -> owner canonical source/parity/dry-run/rollback evidence
  -> independent review + owner retirement decision
  -> consumer cutover + no-legacy-writer verification (owner-run)
  -> owner production acceptance / observed rollback evidence
  -> post-acceptance cleanup PRs (delete/retire legacy assets)
```

Cleanup remains blocked on the following dependency gates:

1. **Acceptance scripts (30):** close port-needed/partially-mapped items or
   record owner-decision dispositions in the mapping before retiring any legacy
   check; never delete based on the literal-reference scan alone.
2. **Candidate Compose/runtime (55 root manifests + staging):** keep while any
   deployment, rollback, schema acceptance, ARM64/QEMU, Coolify, or recovery
   path depends on them. The database-role fixture's unique cross-database
   denial assertion must be ported before that overlay is retired.
3. **Services/schemas/scripts/extensions/dashboards:** `services/` (~1,088
   files), `schemas/postgres/` (747 migrations), `scripts/` (316 files), tests
   (1,026), and optional Directus/Metabase assets remain domain reference or
   transition runtime until per-domain consumer cutover and rollback evidence
   exist. Do not translate migrations mechanically; preserve append-only
   history and historical evidence under `docs/refactor/builds/`.
4. **Workflows/release tooling:** candidate CI/integration gates,
   `deploy-production.yml`, `deploy-staging.yml`, and image publication
   workflows stay until ICP replacement coverage and owner branch-protection
   decisions exist.
5. **Contracts/vendored libraries:** inspect Foundry remappings, license,
   reproducibility and CI use before any change; chain semantics are preserved
   separately from the ICP canister target.
6. **Historical evidence/docs:** keep dated build/audit records immutable;
   update navigation/scope labels without rewriting evidence.

## 6. Non-claims

- No domain is marked retired, no legacy code/data/script/workflow/evidence is
  deleted, and no production cutover, deployment, live import/provider/chain
  write, controller transfer, or production acceptance is claimed.
- The ledger records exact reviewed heads/merge commits and check run IDs; it
  does not convert evidence-collection into owner acceptance.
- Owner inputs (canonical data, observed RPO/RTO, thresholds, reviewers,
  secrets/cycles/controller ownership, retirement decisions) remain separate
  owner gates.
