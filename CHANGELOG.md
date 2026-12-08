# Changelog

## [3.0.0](https://github.com/phdah/sql-semantic-protocol/compare/v2.0.3...v3.0.0) (2026-12-08)


### ⚠ BREAKING CHANGES

* **task-180:** land bounded dialect evidence and typed default transition ([#206](https://github.com/phdah/sql-semantic-protocol/issues/206))
* **physical:** canonical write operations add relation_lifecycle and lifecycle_action; consumers of the closed write-kind union must migrate for protocol 3.0.0.
* **protocol:** certify TASK-157 DDL creation and materialized view identities ([#178](https://github.com/phdah/sql-semantic-protocol/issues/178))
* **protocol:** prove bounded joined UPDATE FROM and DELETE USING state ([#162](https://github.com/phdah/sql-semantic-protocol/issues/162))
* **protocol:** The active write protocol may now emit optional canonical cte_source producer/consumer stages, and physical transition witnesses expose complete local CTE bags. This capability is held for the single v3 release gate TASK-91.
* **protocol:** writes expose an insert_default_values action and default_values flag.
* **protocol:** compose bounded CTE pagination source bags (TASK-135) ([#150](https://github.com/phdah/sql-semantic-protocol/issues/150))
* **protocol:** prove TASK-134 DISTINCT and WITH TIES physical bags ([#148](https://github.com/phdah/sql-semantic-protocol/issues/148))
* **protocol:** compose finite literal fanout through grouped count (TASK-140) ([#149](https://github.com/phdah/sql-semantic-protocol/issues/149))
* **protocol:** prove finite star, PIVOT and UNPIVOT bags (TASK-138) ([#145](https://github.com/phdah/sql-semantic-protocol/issues/145))
* **protocol:** certify TASK-131 scalar and quantified SQL subqueries ([#142](https://github.com/phdah/sql-semantic-protocol/issues/142))
* **subquery:** InSubqueryPredicate::expression() is replaced by operand() returning InSubqueryOperand. JSON IN subquery predicates gain positional tuple expressions and ordered membership_keys. Consumers must handle scalar and tuple forms.
* **task-189:** PhysicalFiniteWindowExact now includes terminal_row_ids and rejected_row_ids. Downstream Rust struct literal initializers must be updated before upgrading.
* **join:** WitnessObligation::JoinPopulation includes an additional_keys field and emitted composite-key plans include the matching JSON property.
* **predicates:** emitted signed_integer_cast nodes now require cast_kind and on_failure, and ordinary CAST failure is reported as on_failure "runtime_dependent"; consumers pinned to the previous signed_integer_cast shape must version-gate or feature-detect.
* **physical:** realize multi-parent and shared-source join populations (TASK-94)
* **protocol:** compose joint physical-source DAG constraints (TASK-93)
* **protocol:** protocol graph now includes physical_nodes and physical_source_plans.
* **protocol:** unify typed constructive witness proofs (TASK-67) ([#89](https://github.com/phdah/sql-semantic-protocol/issues/89))
* **protocol:** write JSON now includes typed state_effect, selection and assignments fields and new write kinds.
* **protocol:** introduce coupled source-row boolean witnesses (TASK-63) ([#84](https://github.com/phdah/sql-semantic-protocol/issues/84))
* **protocol:** model EXISTS and IN subquery membership witnesses (TASK-62) ([#83](https://github.com/phdah/sql-semantic-protocol/issues/83))
* **protocol:** resolved semantics may include typed join witness contracts.
* **protocol:** represent exact ROW_NUMBER and QUALIFY witnesses (TASK-60) ([#81](https://github.com/phdah/sql-semantic-protocol/issues/81))
* **protocol:** add typed grouped HAVING witnesses (TASK-59) ([#80](https://github.com/phdah/sql-semantic-protocol/issues/80))
* the protocol now requires set_operation.membership, including typed witness directions and branch evidence; strict consumers must upgrade or version-gate.

### Features

* **aggregate:** prove TASK-121 grouped and global aggregate bags ([#131](https://github.com/phdah/sql-semantic-protocol/issues/131)) ([f5c1cc1](https://github.com/phdah/sql-semantic-protocol/commit/f5c1cc131f95f2d03f5fee041201ea83f1abd6f3))
* **aggregate:** prove TASK-123 joined aggregate source bags ([#133](https://github.com/phdah/sql-semantic-protocol/issues/133)) ([0c2092c](https://github.com/phdah/sql-semantic-protocol/commit/0c2092cad5ba85fc6eda890d1a70991a57cbc67c))
* **aggregate:** TASK-122 DISTINCT, FILTER and three-valued HAVING bags ([#132](https://github.com/phdah/sql-semantic-protocol/issues/132)) ([cae4258](https://github.com/phdah/sql-semantic-protocol/commit/cae425844681527f7733621f2b17ed35e15fb765))
* **analysis:** certify finite composed predicate graph matrix (TASK-106) ([#114](https://github.com/phdah/sql-semantic-protocol/issues/114)) ([771f6cc](https://github.com/phdah/sql-semantic-protocol/commit/771f6ccbffa946e54e950a6e17e17bfd792163b9))
* **analysis:** certify finite generator bags and vendor boundaries (TASK-139) ([#146](https://github.com/phdah/sql-semantic-protocol/issues/146)) ([d4ee7ca](https://github.com/phdah/sql-semantic-protocol/commit/d4ee7caaf7532bbeb2a252a26715e68193c8ea37))
* **analysis:** classify temporal JSON and vendor outcomes (TASK-105) ([#113](https://github.com/phdah/sql-semantic-protocol/issues/113)) ([3b78dcb](https://github.com/phdah/sql-semantic-protocol/commit/3b78dcb71b61b5b7a032d4fa3142d6ea6ec5d6e9))
* **coverage:** inventory generator SQL semantics (TASK-66) ([#88](https://github.com/phdah/sql-semantic-protocol/issues/88)) ([e720942](https://github.com/phdah/sql-semantic-protocol/commit/e720942b98adad0c4418df3dc7f5f5c59fc214c2))
* **cte:** certify TASK-144 multistep scopes and bounded parent matrix ([#170](https://github.com/phdah/sql-semantic-protocol/issues/170)) ([21a1426](https://github.com/phdah/sql-semantic-protocol/commit/21a142686b97de0ff05e32910076025b3ec78949))
* **cte:** compose filtered and computed CTE producers (TASK-143) ([#169](https://github.com/phdah/sql-semantic-protocol/issues/169)) ([5201257](https://github.com/phdah/sql-semantic-protocol/commit/52012579b07999fb2ec8e187bddfe29d943719a8))
* **cte:** prove bounded recursive CTE outcomes (TASK-142) ([#168](https://github.com/phdah/sql-semantic-protocol/issues/168)) ([634033d](https://github.com/phdah/sql-semantic-protocol/commit/634033d8336e798a5bfa1da294d1c1311f37407a))
* **dbt:** preserve dbt materialization and execution evidence (TASK-174) ([#193](https://github.com/phdah/sql-semantic-protocol/issues/193)) ([6011318](https://github.com/phdah/sql-semantic-protocol/commit/6011318532b5313581c766989dff9402a68d2b47))
* **insert:** certify targeted conflicts and RETURNING (TASK-147) ([#158](https://github.com/phdah/sql-semantic-protocol/issues/158)) ([2c912ef](https://github.com/phdah/sql-semantic-protocol/commit/2c912ef7919cf329fff4a60b3c85bc6011dff188))
* **join:** certify TASK-114 ASOF, temporal and correlated APPLY laws ([#123](https://github.com/phdah/sql-semantic-protocol/issues/123)) ([64ffd4e](https://github.com/phdah/sql-semantic-protocol/commit/64ffd4eecb4abc8d9160d0651b8f5dc05d9c06ca))
* **join:** complete bounded TASK-113 portable join semantics ([#122](https://github.com/phdah/sql-semantic-protocol/issues/122)) ([53edd4d](https://github.com/phdah/sql-semantic-protocol/commit/53edd4d26f7e7f70d5dcdca6c8f3071dfa379d3e))
* **join:** complete TASK-115 finite filtered join and grouped proofs ([#124](https://github.com/phdah/sql-semantic-protocol/issues/124)) ([7acf097](https://github.com/phdah/sql-semantic-protocol/commit/7acf097cf10ece7c44b437b6bd47628883398e6a))
* **join:** implement TASK-111 outer unmatched null-extension proofs ([#120](https://github.com/phdah/sql-semantic-protocol/issues/120)) ([6736cc1](https://github.com/phdah/sql-semantic-protocol/commit/6736cc1e74621ff45fc7014eb0488184a734ef7c))
* **join:** prove task-109 composite inner join bags ([#118](https://github.com/phdah/sql-semantic-protocol/issues/118)) ([8b8cc35](https://github.com/phdah/sql-semantic-protocol/commit/8b8cc354d193dcb40468d208639699fd7e345d67))
* **join:** TASK-110 shared-source three-way join populations ([#119](https://github.com/phdah/sql-semantic-protocol/issues/119)) ([aea66f1](https://github.com/phdah/sql-semantic-protocol/commit/aea66f17e6ada19635194db13697f846b94e0a31))
* **outcomes:** certify TASK-165 standalone output goals and typed histograms ([#182](https://github.com/phdah/sql-semantic-protocol/issues/182)) ([43f2154](https://github.com/phdah/sql-semantic-protocol/commit/43f2154a89e469e1248e5c420cabe9cc3b0beafb))
* **physical:** begin TASK-158 complete-bag ALTER column transitions ([#179](https://github.com/phdah/sql-semantic-protocol/issues/179)) ([c0d1bec](https://github.com/phdah/sql-semantic-protocol/commit/c0d1becb797f27a7cce535a5b92fd4f5540890c9))
* **physical:** begin TASK-96 exact projection inversion and histogram reconciliation ([#102](https://github.com/phdah/sql-semantic-protocol/issues/102)) ([5db2a05](https://github.com/phdah/sql-semantic-protocol/commit/5db2a0554f88ad92fe12c9d532dac4b04accb71f))
* **physical:** certify bounded ordered SQL lifecycle (TASK-160) ([#181](https://github.com/phdah/sql-semantic-protocol/issues/181)) ([7af4c12](https://github.com/phdah/sql-semantic-protocol/commit/7af4c128d5bc5785982ccdcd6bc7fed603651938))
* **physical:** certify TASK-166 shared-source terminal goal proofs ([fbb12e7](https://github.com/phdah/sql-semantic-protocol/commit/fbb12e7c680ac5f68d42bd117865acb0962768c4))
* **physical:** certify TASK-168 correlated tuple and fanout proofs ([#185](https://github.com/phdah/sql-semantic-protocol/issues/185)) ([cf5934d](https://github.com/phdah/sql-semantic-protocol/commit/cf5934d718655384b63e387cb8a6fff6dd73e1cc))
* **physical:** classify TASK-163 transaction session boundaries ([#190](https://github.com/phdah/sql-semantic-protocol/issues/190)) ([bfd8a47](https://github.com/phdah/sql-semantic-protocol/commit/bfd8a47af156d39dca2914d30c83e39ba2568501))
* **physical:** complete JOIN, GROUP, QUALIFY, sets and membership composition (TASK-95) ([#101](https://github.com/phdah/sql-semantic-protocol/issues/101)) ([62d26ae](https://github.com/phdah/sql-semantic-protocol/commit/62d26aeee7082bfd992ecc705dd990681220a100))
* **physical:** complete TASK-97 cardinality and closed-world negative proofs ([#103](https://github.com/phdah/sql-semantic-protocol/issues/103)) ([46517ff](https://github.com/phdah/sql-semantic-protocol/commit/46517ff39997ea835ddc18b82c078750cb6ce030))
* **physical:** implement bounded table lifecycle transitions (TASK-159) ([#180](https://github.com/phdah/sql-semantic-protocol/issues/180)) ([a26ae99](https://github.com/phdah/sql-semantic-protocol/commit/a26ae99a0e538b8c03d023db03d015fa2db1cb40))
* **physical:** implement TASK-167 shared grouped window/set terminal proofs ([#184](https://github.com/phdah/sql-semantic-protocol/issues/184)) ([d64d47d](https://github.com/phdah/sql-semantic-protocol/commit/d64d47da6f0fc444461dcacf368a3417e1c26630))
* **physical:** introduce TASK-161 typed sequential state graph ([#188](https://github.com/phdah/sql-semantic-protocol/issues/188)) ([d50b9f5](https://github.com/phdah/sql-semantic-protocol/commit/d50b9f517496e029c706a25f7ef5c8ea6e4f7dc7))
* **physical:** land operator-composition baseline (TASK-95 partial) ([772bbb7](https://github.com/phdah/sql-semantic-protocol/commit/772bbb77c54198969e51e57e24cf1161b8f993ce))
* **physical:** prove TASK-162 DuckDB transaction boundaries ([#189](https://github.com/phdah/sql-semantic-protocol/issues/189)) ([38a0245](https://github.com/phdah/sql-semantic-protocol/commit/38a0245107df1d396b08e1dd0a43d46baac62152))
* **physical:** realize multi-parent and shared-source join populations (TASK-94) ([c415b52](https://github.com/phdah/sql-semantic-protocol/commit/c415b52b196b93dfbb2ac05cfecac17b7bccd42d))
* **physical:** realize ordered DML source states (TASK-98) ([#104](https://github.com/phdah/sql-semantic-protocol/issues/104)) ([c555b4c](https://github.com/phdah/sql-semantic-protocol/commit/c555b4c572243f78c14a36bc8c7b662850eaab41))
* **predicates:** bounded typed witnesses and TASK-70 child queue ([#108](https://github.com/phdah/sql-semantic-protocol/issues/108)) ([93b52e7](https://github.com/phdah/sql-semantic-protocol/commit/93b52e78f5425e43ac6a94af2a2d8b4e9d4c9ab8))
* **predicates:** certify pattern, collation and null-safe expression laws (TASK-104) ([#112](https://github.com/phdah/sql-semantic-protocol/issues/112)) ([18e5beb](https://github.com/phdah/sql-semantic-protocol/commit/18e5beb3be1d690d46a688461c8f620ca95dfdeb))
* **predicates:** implement TASK-101 signed arithmetic proofs ([#109](https://github.com/phdah/sql-semantic-protocol/issues/109)) ([3632c82](https://github.com/phdah/sql-semantic-protocol/commit/3632c82e7c55bfb84530d41a8debc6cee5fbae44))
* **predicates:** implement TASK-102 computed CASE/COALESCE/NULLIF proofs ([#110](https://github.com/phdah/sql-semantic-protocol/issues/110)) ([7ca42b1](https://github.com/phdah/sql-semantic-protocol/commit/7ca42b11e3508ce06ca5b429b54c803c13ba3456))
* **predicates:** prove correlated cross-column joint constraints (TASK-103) ([#111](https://github.com/phdah/sql-semantic-protocol/issues/111)) ([e7396c4](https://github.com/phdah/sql-semantic-protocol/commit/e7396c47b53ee1055f7e70c0b36cb6c5bf734bef))
* **protocol:** add typed grouped HAVING witnesses (TASK-59) ([#80](https://github.com/phdah/sql-semantic-protocol/issues/80)) ([169a1bf](https://github.com/phdah/sql-semantic-protocol/commit/169a1bf87635554e2e292b8cdfb3d9a341002211))
* **protocol:** certify INSERT SELECT and CTE physical-state proofs ([#157](https://github.com/phdah/sql-semantic-protocol/issues/157)) ([15e9e77](https://github.com/phdah/sql-semantic-protocol/commit/15e9e77b8d720e83ec847092f19d5a447564b2a7))
* **protocol:** certify TASK-131 scalar and quantified SQL subqueries ([#142](https://github.com/phdah/sql-semantic-protocol/issues/142)) ([1cc73b4](https://github.com/phdah/sql-semantic-protocol/commit/1cc73b458c54bb91a560876a78188ee595201770))
* **protocol:** certify TASK-157 DDL creation and materialized view identities ([#178](https://github.com/phdah/sql-semantic-protocol/issues/178)) ([fb2ded3](https://github.com/phdah/sql-semantic-protocol/commit/fb2ded3cd1bd4a96bd4f78391a9e31675355eff0))
* **protocol:** compose bounded CTE pagination source bags (TASK-135) ([#150](https://github.com/phdah/sql-semantic-protocol/issues/150)) ([5b44c1c](https://github.com/phdah/sql-semantic-protocol/commit/5b44c1cc2c95d9b6a743df79b5575f5fb73a8241))
* **protocol:** compose finite literal fanout through grouped count (TASK-140) ([#149](https://github.com/phdah/sql-semantic-protocol/issues/149)) ([7f98037](https://github.com/phdah/sql-semantic-protocol/commit/7f98037a0a7db7e4b01f31f763351b1eae233342))
* **protocol:** compose joint physical-source DAG constraints (TASK-93) ([1ff5f62](https://github.com/phdah/sql-semantic-protocol/commit/1ff5f6263e459af159db1095431e1f3cf6aa6b4a))
* **protocol:** define typed exact join witness obligations (TASK-61) ([#82](https://github.com/phdah/sql-semantic-protocol/issues/82)) ([2ee263f](https://github.com/phdah/sql-semantic-protocol/commit/2ee263fff2accd09d93d6dd272e551d777cfc607))
* **protocol:** establish canonical physical-source DAG foundation (TASK-68) ([#92](https://github.com/phdah/sql-semantic-protocol/issues/92)) ([fd5f2f4](https://github.com/phdah/sql-semantic-protocol/commit/fd5f2f470b2c61b136e3203b4bfd1f1957d8a32c))
* **protocol:** implement TASK-145 finite INSERT VALUES and DEFAULT VALUES ([#155](https://github.com/phdah/sql-semantic-protocol/issues/155)) ([92f595d](https://github.com/phdah/sql-semantic-protocol/commit/92f595d9d355e79e406f01009c0d8d956395ae16))
* **protocol:** introduce closed-world bag cardinality laws (TASK-69) ([#90](https://github.com/phdah/sql-semantic-protocol/issues/90)) ([5805465](https://github.com/phdah/sql-semantic-protocol/commit/5805465865bfd9f83b2714c8c2bba4714bc08e5a))
* **protocol:** introduce coupled source-row boolean witnesses (TASK-63) ([#84](https://github.com/phdah/sql-semantic-protocol/issues/84)) ([18d2119](https://github.com/phdah/sql-semantic-protocol/commit/18d2119e69eda881ec99f9f645dde76774573079))
* **protocol:** introduce optional output cardinality and distribution goals (TASK-64) ([#85](https://github.com/phdah/sql-semantic-protocol/issues/85)) ([0a8e575](https://github.com/phdah/sql-semantic-protocol/commit/0a8e575e9fb73b6cec64214ba6774dfae516cde9))
* **protocol:** model EXISTS and IN subquery membership witnesses (TASK-62) ([#83](https://github.com/phdah/sql-semantic-protocol/issues/83)) ([d7ba9ad](https://github.com/phdah/sql-semantic-protocol/commit/d7ba9ad3d71966efa55a964a6fcd125b7c191130))
* **protocol:** model partial DML before/after state effects (TASK-65) ([#86](https://github.com/phdah/sql-semantic-protocol/issues/86)) ([642879a](https://github.com/phdah/sql-semantic-protocol/commit/642879a17c786e5093c4a4d92ae34818f03c43fa))
* **protocol:** preserve TASK-136 sampling evidence without exact membership claims ([#151](https://github.com/phdah/sql-semantic-protocol/issues/151)) ([86912e8](https://github.com/phdah/sql-semantic-protocol/commit/86912e8f60b3a9c2d856a073c851e4dc460bcf72))
* **protocol:** prove bounded joined UPDATE FROM and DELETE USING state ([#162](https://github.com/phdah/sql-semantic-protocol/issues/162)) ([aeca2ba](https://github.com/phdah/sql-semantic-protocol/commit/aeca2ba44ccf71354767bc1c0a5754d96a29dfdc))
* **protocol:** prove finite star, PIVOT and UNPIVOT bags (TASK-138) ([#145](https://github.com/phdah/sql-semantic-protocol/issues/145)) ([f300743](https://github.com/phdah/sql-semantic-protocol/commit/f3007435ad17ea3d675f3317ecdaf107e1ddb77a))
* **protocol:** prove TASK-134 DISTINCT and WITH TIES physical bags ([#148](https://github.com/phdah/sql-semantic-protocol/issues/148)) ([daf83cf](https://github.com/phdah/sql-semantic-protocol/commit/daf83cf0797d8e6d11b3f5051f064a61b757cec1))
* **protocol:** represent exact ROW_NUMBER and QUALIFY witnesses (TASK-60) ([#81](https://github.com/phdah/sql-semantic-protocol/issues/81)) ([fc194fe](https://github.com/phdah/sql-semantic-protocol/commit/fc194fe7128cfae226f36c6408b60ee4bac527ef))
* **protocol:** unify typed constructive witness proofs (TASK-67) ([#89](https://github.com/phdah/sql-semantic-protocol/issues/89)) ([77c2d78](https://github.com/phdah/sql-semantic-protocol/commit/77c2d782183b45701dd51f7013577f5ca55ca741))
* prove exact branch-aware SQL set membership witnesses (TASK-58) ([#78](https://github.com/phdah/sql-semantic-protocol/issues/78)) ([e83d39e](https://github.com/phdah/sql-semantic-protocol/commit/e83d39ef3bf23e233a7e8b9f2baf6774db7451be))
* **schema:** complete bounded TASK-79 physical witness proof ([#107](https://github.com/phdah/sql-semantic-protocol/issues/107)) ([1e46639](https://github.com/phdah/sql-semantic-protocol/commit/1e466390baf9ff05abca1ebf79c303f3bf67ca32))
* **set:** certify bounded alignment and row shaping (TASK-119) ([#129](https://github.com/phdah/sql-semantic-protocol/issues/129)) ([54b5e17](https://github.com/phdah/sql-semantic-protocol/commit/54b5e17173cd3d141a32f631d3b272c930bd488c))
* **set:** prove nested shared-source set bag trees (TASK-118) ([#128](https://github.com/phdah/sql-semantic-protocol/issues/128)) ([4c31c61](https://github.com/phdah/sql-semantic-protocol/commit/4c31c619f5f094a0339a2773b1e76c85c07989a8))
* **set:** prove two-column bag and NULL source laws (TASK-117) ([#127](https://github.com/phdah/sql-semantic-protocol/issues/127)) ([07a2775](https://github.com/phdah/sql-semantic-protocol/commit/07a2775e22481b22964143c3f4af59599d172c66))
* **subqueries:** sign off TASK-132 composite and dbt producer proofs ([#143](https://github.com/phdah/sql-semantic-protocol/issues/143)) ([72d10f5](https://github.com/phdah/sql-semantic-protocol/commit/72d10f5ed59b0284228c3a299d2db2eb0fcd1a0a))
* **subquery:** prove complete finite EXISTS/NOT EXISTS bags (TASK-129) ([#140](https://github.com/phdah/sql-semantic-protocol/issues/140)) ([24e643d](https://github.com/phdah/sql-semantic-protocol/commit/24e643dd9d82f4a5b0debcf33c9e4c3f2087a275))
* **subquery:** prove scalar and tuple IN/NOT IN physical bags (TASK-130) ([9d3d171](https://github.com/phdah/sql-semantic-protocol/commit/9d3d1717be18983b48441b679e2792927645cfb6))
* **task-112:** certify nullable SEMI and ANTI source populations ([#121](https://github.com/phdah/sql-semantic-protocol/issues/121)) ([8da73c9](https://github.com/phdah/sql-semantic-protocol/commit/8da73c929dfdc007ce4b9910877f276df345aa1d))
* **task-125:** prove peer-aware ROW_NUMBER, RANK and DENSE_RANK bags ([#135](https://github.com/phdah/sql-semantic-protocol/issues/135)) ([2405cbb](https://github.com/phdah/sql-semantic-protocol/commit/2405cbb42710ad3e331cfb7cd0d73b7e0044a44f))
* **task-126:** prove navigation and bounded ROWS bags ([#136](https://github.com/phdah/sql-semantic-protocol/issues/136)) ([40929a4](https://github.com/phdah/sql-semantic-protocol/commit/40929a4b2bb539308675fba0603c195ccfd28700))
* **task-127:** compose deterministic QUALIFY ranking comparisons ([#138](https://github.com/phdah/sql-semantic-protocol/issues/138)) ([95d2325](https://github.com/phdah/sql-semantic-protocol/commit/95d2325ab341044447a74b8d02510049f08ad394))
* **task-133:** prove deterministic direct pagination bags ([#147](https://github.com/phdah/sql-semantic-protocol/issues/147)) ([3a177b9](https://github.com/phdah/sql-semantic-protocol/commit/3a177b92cf4e6a2072c11126a48ad236b715c047))
* **task-137:** canonical VALUES and array fanout proofs ([#144](https://github.com/phdah/sql-semantic-protocol/issues/144)) ([83ac4b5](https://github.com/phdah/sql-semantic-protocol/commit/83ac4b582dfafad150759fd38e66f68068b07146))
* **task-153:** prove ordered matched MERGE row identities ([954b679](https://github.com/phdah/sql-semantic-protocol/commit/954b679ae681bf2be8a9e28e97b0860e2cb7d474))
* **task-164:** certify ordered mixed-script state and final targets ([#191](https://github.com/phdah/sql-semantic-protocol/issues/191)) ([7ac7887](https://github.com/phdah/sql-semantic-protocol/commit/7ac788788849802dd8efae5dd4bff832a541d480))
* **TASK-169:** represent per-source per-terminal outcome vectors ([#209](https://github.com/phdah/sql-semantic-protocol/issues/209)) ([99d710a](https://github.com/phdah/sql-semantic-protocol/commit/99d710a46bfd5595b718e642da6802ba1f3ac5c5))
* **TASK-170:** Enumerate all constructive rejection alternatives ([#211](https://github.com/phdah/sql-semantic-protocol/issues/211)) ([598236f](https://github.com/phdah/sql-semantic-protocol/commit/598236f1fce22b4f15de3278b2171a3d20551279))
* **TASK-171:** Specify seeded reachability and global compatibility ([#212](https://github.com/phdah/sql-semantic-protocol/issues/212)) ([9f73183](https://github.com/phdah/sql-semantic-protocol/commit/9f7318344276e00cda5b7524d1794c4aecc16ebc))
* **TASK-172:** compose project-wide terminal snapshots ([#213](https://github.com/phdah/sql-semantic-protocol/issues/213)) ([4837157](https://github.com/phdah/sql-semantic-protocol/commit/483715713d54036900948447f1656e2087cd9b05))
* **task-180:** land bounded dialect evidence and typed default transition ([#206](https://github.com/phdah/sql-semantic-protocol/issues/206)) ([ec51751](https://github.com/phdah/sql-semantic-protocol/commit/ec51751d624d451f5d6efc42de4f1007f5a455da))
* **task-189:** prove common aggregate windows on complete source bags ([#137](https://github.com/phdah/sql-semantic-protocol/issues/137)) ([4da16b7](https://github.com/phdah/sql-semantic-protocol/commit/4da16b79c3ce75bc36d4d404a4aa94ef239cb16d))
* **task-194:** certify set bags and resolve bounded BY NAME output alignment ([#200](https://github.com/phdah/sql-semantic-protocol/issues/200)) ([40f450f](https://github.com/phdah/sql-semantic-protocol/commit/40f450f036a83400df4027bf36494a574331896f))
* **task-195:** certify 468 window/group/order cells and sign off bounded acceptance ([#201](https://github.com/phdah/sql-semantic-protocol/issues/201)) ([36160c7](https://github.com/phdah/sql-semantic-protocol/commit/36160c7dc9a93560d494a8d44ca1b45dea7fb1be))
* **task-196:** certify original schema, DML and DDL outcomes ([#202](https://github.com/phdah/sql-semantic-protocol/issues/202)) ([81a6676](https://github.com/phdah/sql-semantic-protocol/commit/81a667634b46f49efdd7bf604863fb8591560794))
* **window:** complete filtered QUALIFY and sign off TASK-74 ([#154](https://github.com/phdah/sql-semantic-protocol/issues/154)) ([f0d0fd2](https://github.com/phdah/sql-semantic-protocol/commit/f0d0fd2ece27915469859e561e0029d5c3e60cdf))
* **window:** implement deterministic NTILE and peer-aware frames (TASK-128) ([#139](https://github.com/phdah/sql-semantic-protocol/issues/139)) ([ab251ac](https://github.com/phdah/sql-semantic-protocol/commit/ab251acb3891783604cb2c199e9dc885c12852eb))
* **writes:** prove TASK-149 single-target update and delete effects ([#161](https://github.com/phdah/sql-semantic-protocol/issues/161)) ([9b8be6b](https://github.com/phdah/sql-semantic-protocol/commit/9b8be6b5068953ec41d8a08e99cb62069be76388))
* **writes:** support bounded target-qualified RETURNING (TASK-151) ([#163](https://github.com/phdah/sql-semantic-protocol/issues/163)) ([d0a57b4](https://github.com/phdah/sql-semantic-protocol/commit/d0a57b47a3aabf92403ff8489517d938c1a5629a))


### Bug Fixes

* **analysis:** canonical row-selection exactness for equivalent TOP FETCH LIMIT ([6d824e5](https://github.com/phdah/sql-semantic-protocol/commit/6d824e5e2ccc85e9b0e01753f5dc07e1039145f5))
* **analysis:** canonical unsupported STRUCT cast reason for generic custom AST variant ([25fbf2d](https://github.com/phdah/sql-semantic-protocol/commit/25fbf2d95feedede620898494ec301facddc0da2))
* **analysis:** canonicalize TOP FETCH LIMIT exactness only for certified direct pages ([b2a8397](https://github.com/phdah/sql-semantic-protocol/commit/b2a839766c0c8454c33368a159f10e1a313036a8))
* **analysis:** centralize stable fail-closed diagnostic for AST variant casts ([42a9436](https://github.com/phdah/sql-semantic-protocol/commit/42a9436742d948c272e9614bd31171952fa15e96))
* **analysis:** correct parentheses in grouped row-count guard ([88a0e2a](https://github.com/phdah/sql-semantic-protocol/commit/88a0e2a72ed3d8834594a7026685ae657fe4675b))
* **analysis:** fail closed on function-form grouping in grouped row count proof ([fbddcd8](https://github.com/phdah/sql-semantic-protocol/commit/fbddcd8dcee1fcaa60f18d6d22c8f9baf2605d44))
* **analysis:** make unsupported STRUCT CAST reason parser-spelling invariant ([1ad8959](https://github.com/phdah/sql-semantic-protocol/commit/1ad8959600d805f8bd60428cb6ad7adcf043f2c5))
* **analysis:** normalize ROLLUP CUBE function-form AST before physical proof ([6ded1e1](https://github.com/phdah/sql-semantic-protocol/commit/6ded1e1cd79b840c830133304b003249f7b62783))
* **analysis:** preserve existing LIMIT residual identity while normalizing TOP FETCH ([c783c4f](https://github.com/phdah/sql-semantic-protocol/commit/c783c4fae412ea0172ab29b8d59e49b4530bd90c))
* **analysis:** preserve TASK-141 lexical CTE source identity ([#167](https://github.com/phdah/sql-semantic-protocol/issues/167)) ([29b5cc8](https://github.com/phdah/sql-semantic-protocol/commit/29b5cc874d621727075dd0d9ad6d2c611c3ed511))
* **backlog:** align scope-split queue phase slugs with committed task filenames ([0d1fce6](https://github.com/phdah/sql-semantic-protocol/commit/0d1fce680732c9af7319c1e3a3b8d1baeefe2cd5))
* **bag:** distinguish logical populations and join-key expressions after TASK-69 ([#91](https://github.com/phdah/sql-semantic-protocol/issues/91)) ([5d9e236](https://github.com/phdah/sql-semantic-protocol/commit/5d9e23694daf6cac5723161c8a95fb39ecc9ff7b))
* **dbt:** complete TASK-175 qualified relation and FK evidence ([#194](https://github.com/phdah/sql-semantic-protocol/issues/194)) ([9b63f76](https://github.com/phdah/sql-semantic-protocol/commit/9b63f7627f47ff404055be5f63305a9a5c513186))
* **metadata:** establish TASK-173 source authority and absence evidence ([#192](https://github.com/phdah/sql-semantic-protocol/issues/192)) ([b7d76d4](https://github.com/phdah/sql-semantic-protocol/commit/b7d76d448bb8ddc2e09662b5438f52a5b3ba38f8))
* **TASK-204:** preserve parent identity and bypass download proxy ([7758ba2](https://github.com/phdah/sql-semantic-protocol/commit/7758ba2b9c72e4ad8161eba3ba40b6ec226ba16c))
* **TASK-204:** require bounded child acceptance coverage ([6d394e2](https://github.com/phdah/sql-semantic-protocol/commit/6d394e2f4b83971adf9f7db5a3415f8d28976a8e))
* **TASK-217:** reclaim package artifacts before checks ([e181199](https://github.com/phdah/sql-semantic-protocol/commit/e18119925ff3990e2e592c4197f527c66a71334f))
* **tests:** fail closed on future value-domain variants ([e2719b0](https://github.com/phdah/sql-semantic-protocol/commit/e2719b03a414e257656825d5b5f2a832c43aba10))
* **tests:** pass source state by slice reference for strict Clippy ([f930039](https://github.com/phdah/sql-semantic-protocol/commit/f930039d47511dcba47f934854f3477abea9b282))

## [2.0.3](https://github.com/phdah/sql-semantic-protocol/compare/v2.0.2...v2.0.3) (2026-10-08)


### Bug Fixes

* **dbt:** emit typed schemas for constraint-only physical sources (TASK-57) ([#75](https://github.com/phdah/sql-semantic-protocol/issues/75)) ([52744c2](https://github.com/phdah/sql-semantic-protocol/commit/52744c2a20dffcdfc38fc7abefaf9c91f783880c))

## [2.0.2](https://github.com/phdah/sql-semantic-protocol/compare/v2.0.1...v2.0.2) (2026-10-08)


### Bug Fixes

* **dbt:** resolve source relationships tests without attached_node ([#72](https://github.com/phdah/sql-semantic-protocol/issues/72)) ([355a992](https://github.com/phdah/sql-semantic-protocol/commit/355a99238c8e75f1e5969ef945481f3241c99c43))

## [2.0.1](https://github.com/phdah/sql-semantic-protocol/compare/v2.0.0...v2.0.1) (2026-10-08)


### Bug Fixes

* **cli:** present grouped, terminal-aware help ([#71](https://github.com/phdah/sql-semantic-protocol/issues/71)) ([be711f0](https://github.com/phdah/sql-semantic-protocol/commit/be711f0f40d2cfe97e589008b685b517bf9f192b))

## [2.0.0](https://github.com/phdah/sql-semantic-protocol/compare/v1.0.1...v2.0.0) (2026-10-08)


### ⚠ BREAKING CHANGES

* **protocol:** classify residual causes and normalize boolean predicates ([#66](https://github.com/phdah/sql-semantic-protocol/issues/66))

### Features

* **analysis:** compose CASE branch source domains ([#51](https://github.com/phdah/sql-semantic-protocol/issues/51)) ([f5f9974](https://github.com/phdah/sql-semantic-protocol/commit/f5f9974ad34ae84aba259b33df7cb87b878cce4f))
* **analysis:** retain typed comparison domains with explicit assumptions (TASK-53) ([#65](https://github.com/phdah/sql-semantic-protocol/issues/65)) ([c5e359a](https://github.com/phdah/sql-semantic-protocol/commit/c5e359a7e114a94002fd66fb21b930bc315548ab))
* **analysis:** type domain literals from source schemas ([#59](https://github.com/phdah/sql-semantic-protocol/issues/59)) ([1c8f086](https://github.com/phdah/sql-semantic-protocol/commit/1c8f0862d82bdf7f64b0059f47e8ccf8ca97c453))
* **constraints:** add canonical column constraints ([#45](https://github.com/phdah/sql-semantic-protocol/issues/45)) ([ed92419](https://github.com/phdah/sql-semantic-protocol/commit/ed92419ea2f70e514365b4cf5dda49a0a9514d5d))
* **constraints:** define NULL and accepted-value typing semantics ([#54](https://github.com/phdah/sql-semantic-protocol/issues/54)) ([2e6998e](https://github.com/phdah/sql-semantic-protocol/commit/2e6998e4ff3426b7aa393bf48279e00cace30745))
* **dbt:** analyze typed manifests without catalog.json ([#61](https://github.com/phdah/sql-semantic-protocol/issues/61)) ([6c506ab](https://github.com/phdah/sql-semantic-protocol/commit/6c506ab98c50fb33891b12acab44a5245961e7ea))
* **dbt:** fall back to manifest column types ([#46](https://github.com/phdah/sql-semantic-protocol/issues/46)) ([117cd10](https://github.com/phdah/sql-semantic-protocol/commit/117cd10b05512ba76ff185c00b7219f9d741d673))
* expose composed physical join equalities ([#58](https://github.com/phdah/sql-semantic-protocol/issues/58)) ([adcaccc](https://github.com/phdah/sql-semantic-protocol/commit/adcaccc5a1ec07450347abda472f701f6f6ee625))
* **odcs:** add v3.2 external metadata adapter ([#47](https://github.com/phdah/sql-semantic-protocol/issues/47)) ([d2b4de9](https://github.com/phdah/sql-semantic-protocol/commit/d2b4de9f3f0e029a2d3d785606c490f16b7567be))
* **protocol:** add canonical relation key constraints ([#44](https://github.com/phdah/sql-semantic-protocol/issues/44)) ([dcc8680](https://github.com/phdah/sql-semantic-protocol/commit/dcc8680d1c5bc6970cf3f96da8d80e5958cfa00b))
* **protocol:** define row-condition exactness ([#55](https://github.com/phdah/sql-semantic-protocol/issues/55)) ([e1c54dd](https://github.com/phdah/sql-semantic-protocol/commit/e1c54dd5243e076e30122a25eff2f1f10f6b9cda))
* **protocol:** emit CASE branch source domains ([#42](https://github.com/phdah/sql-semantic-protocol/issues/42)) ([4cb53db](https://github.com/phdah/sql-semantic-protocol/commit/4cb53db21c8c3bb5921cdb8e6d2111829b06ebf0))
* **schema:** validate query and constraint references against typed evidence ([#60](https://github.com/phdah/sql-semantic-protocol/issues/60)) ([4976351](https://github.com/phdah/sql-semantic-protocol/commit/49763513c380eca31206c307ccb3f71822533e18))


### Bug Fixes

* **analysis:** carry CTE and derived-table semantics ([#40](https://github.com/phdah/sql-semantic-protocol/issues/40)) ([8fe27a4](https://github.com/phdah/sql-semantic-protocol/commit/8fe27a43ac570bd1b7ba13609374f4776aec344a))
* **analysis:** normalize timestamp bounds (TASK-55) ([#67](https://github.com/phdah/sql-semantic-protocol/issues/67)) ([f86f0d6](https://github.com/phdah/sql-semantic-protocol/commit/f86f0d611c1bcb79a0b02eb1ebcd7bbb434b468d))
* **analysis:** normalize timezone-aware timestamp literal spellings (TASK-56) ([#68](https://github.com/phdah/sql-semantic-protocol/issues/68)) ([49b5b99](https://github.com/phdah/sql-semantic-protocol/commit/49b5b99a9d7edac629f04e6271d17a095ec00279))
* **analysis:** resolve local joins to physical columns ([#49](https://github.com/phdah/sql-semantic-protocol/issues/49)) ([5a34eda](https://github.com/phdah/sql-semantic-protocol/commit/5a34edab03f558d73296999db4a6ef9c28f973b9))
* **analysis:** stop mapping domains through computed columns ([#48](https://github.com/phdah/sql-semantic-protocol/issues/48)) ([4e2d4f1](https://github.com/phdah/sql-semantic-protocol/commit/4e2d4f1a706797060d6fed43251999e4c8200fb3))
* **analysis:** surface local predicate semantics ([#50](https://github.com/phdah/sql-semantic-protocol/issues/50)) ([c2d5956](https://github.com/phdah/sql-semantic-protocol/commit/c2d595686961a4111a67f8cf1e1681e5a722f3f0))
* carry exactness through local relations and composition ([#57](https://github.com/phdah/sql-semantic-protocol/issues/57)) ([7521077](https://github.com/phdah/sql-semantic-protocol/commit/7521077f7ee0da2344de8625dcfad2748c111281))
* **dbt:** report unsupported constraint metadata ([#53](https://github.com/phdah/sql-semantic-protocol/issues/53)) ([2254f18](https://github.com/phdah/sql-semantic-protocol/commit/2254f1829d77b4eac92fcc92027a31baf8d1ae1d))
* **dbt:** resolve canonical foreign key targets ([#52](https://github.com/phdah/sql-semantic-protocol/issues/52)) ([e1a7957](https://github.com/phdah/sql-semantic-protocol/commit/e1a795744dfd2fd3051c990855810047bfbbee13))
* **protocol:** classify residual causes and normalize boolean predicates ([#66](https://github.com/phdah/sql-semantic-protocol/issues/66)) ([3a4d3c6](https://github.com/phdah/sql-semantic-protocol/commit/3a4d3c6870d38eb9310af54a9533806e8098a05c))

## [1.0.1](https://github.com/phdah/sql-semantic-protocol/compare/v1.0.0...v1.0.1) (2026-10-04)


### Bug Fixes

* **ci:** identify crates.io recovery requests ([#37](https://github.com/phdah/sql-semantic-protocol/issues/37)) ([e7ac121](https://github.com/phdah/sql-semantic-protocol/commit/e7ac12153a41b3178e0894d753249bfbcf726d84))
* **ci:** recover unpublished tagged crate ([#32](https://github.com/phdah/sql-semantic-protocol/issues/32)) ([7833d86](https://github.com/phdah/sql-semantic-protocol/commit/7833d86e3971ebfce9f4f535a19febac167c8713))

## [1.0.0](https://github.com/phdah/sql-semantic-protocol/compare/v0.2.0...v1.0.0) (2026-10-04)


### Features

* **analysis:** analyze output columns and lineage ([#6](https://github.com/phdah/sql-semantic-protocol/issues/6)) ([51677fe](https://github.com/phdah/sql-semantic-protocol/commit/51677fe52291994383cc086bc9c553ce5ae5dfdc))
* **analysis:** analyze relations joins and dependencies ([#5](https://github.com/phdah/sql-semantic-protocol/issues/5)) ([61258b3](https://github.com/phdah/sql-semantic-protocol/commit/61258b39e7875a635a40dcc805d9d929936e2c6f))
* **analysis:** analyze SQL set operations ([#17](https://github.com/phdah/sql-semantic-protocol/issues/17)) ([261d502](https://github.com/phdah/sql-semantic-protocol/commit/261d50258db6d2df04ab32663576e5b0b91d95db))
* **analysis:** analyze window functions ([#18](https://github.com/phdah/sql-semantic-protocol/issues/18)) ([a258125](https://github.com/phdah/sql-semantic-protocol/commit/a25812589bc512939f3c2271e62b8b1149154055))
* **analysis:** capture ddl-produced relation identities ([#13](https://github.com/phdah/sql-semantic-protocol/issues/13)) ([af524e3](https://github.com/phdah/sql-semantic-protocol/commit/af524e36beb5c5b9faf07a1f3ddd4c5a7b96f6d6))
* **analysis:** derive column value domains ([#7](https://github.com/phdah/sql-semantic-protocol/issues/7)) ([6a409f8](https://github.com/phdah/sql-semantic-protocol/commit/6a409f8f75ae95cc70d32106c9eddeb17e1d4b88))
* **analysis:** derive output column value domains ([#21](https://github.com/phdah/sql-semantic-protocol/issues/21)) ([59b1fb2](https://github.com/phdah/sql-semantic-protocol/commit/59b1fb21e3db153422fc106e4540f0edca3f24f7))
* **analysis:** expand aggregation and grouping semantics ([#19](https://github.com/phdah/sql-semantic-protocol/issues/19)) ([baefe6d](https://github.com/phdah/sql-semantic-protocol/commit/baefe6d1f6de9b4c3d7454470f7494704b22b0ff))
* **analysis:** expand subquery and table-source semantics ([#20](https://github.com/phdah/sql-semantic-protocol/issues/20)) ([74e9167](https://github.com/phdah/sql-semantic-protocol/commit/74e9167852f040170a4a614e79b9ba29fd8455d4))
* **analysis:** link DML-produced transformations ([#25](https://github.com/phdah/sql-semantic-protocol/issues/25)) ([40acdb7](https://github.com/phdah/sql-semantic-protocol/commit/40acdb75e4804ac88bd21589c35ac6de410d9a4b))
* **analysis:** normalize expressions and predicates ([#4](https://github.com/phdah/sql-semantic-protocol/issues/4)) ([ec15f2e](https://github.com/phdah/sql-semantic-protocol/commit/ec15f2ea6d5de2afe7da0ca07f114d087cbb6339))
* **analysis:** represent unsupported semantics ([#3](https://github.com/phdah/sql-semantic-protocol/issues/3)) ([4bba3a9](https://github.com/phdah/sql-semantic-protocol/commit/4bba3a9453f302d9c7b5e2e8885668639fde422b))
* **api:** accept multiple SQL inputs ([#12](https://github.com/phdah/sql-semantic-protocol/issues/12)) ([24967f1](https://github.com/phdah/sql-semantic-protocol/commit/24967f1f5e07b383bb80f3e5a70ff149b6dc712a))
* **api:** construct canonical datatype fields ([0749650](https://github.com/phdah/sql-semantic-protocol/commit/074965053ac11ec0eebd5b9173a562ed38dd4f3d))
* **api:** establish library-first analysis API ([#2](https://github.com/phdah/sql-semantic-protocol/issues/2)) ([5efc586](https://github.com/phdah/sql-semantic-protocol/commit/5efc586e3ea392f1246e2dfc847ec63302594e75))
* **api:** expose canonical datatype model ([0b991bf](https://github.com/phdah/sql-semantic-protocol/commit/0b991bfdacfdfa9805f40165a1f7527a3421b597))
* **api:** expose complete dbt artifact adapter ([0ad829f](https://github.com/phdah/sql-semantic-protocol/commit/0ad829fc2d7fa66d8f8f02b9ea05c260b90f9058))
* **api:** expose dialect selection for consumers ([db523d9](https://github.com/phdah/sql-semantic-protocol/commit/db523d97feaa07b461fef84d78855f78674a1cc9))
* **api:** expose schema completeness ([c1b79ea](https://github.com/phdah/sql-semantic-protocol/commit/c1b79ea1eb5616c3435e67b913a2ec9b7f7b5e20))
* **bundle:** link relation dependency graph ([#14](https://github.com/phdah/sql-semantic-protocol/issues/14)) ([a15c751](https://github.com/phdah/sql-semantic-protocol/commit/a15c751bfa2aafcf1ab9acf83d25aa2b8c9a6837))
* **bundle:** preserve source schema metadata ([7d777a8](https://github.com/phdah/sql-semantic-protocol/commit/7d777a86f8a91264aaec35f8f7cc145b86b960e2))
* **bundle:** select explicit target outcomes ([#23](https://github.com/phdah/sql-semantic-protocol/issues/23)) ([4575583](https://github.com/phdah/sql-semantic-protocol/commit/4575583ff25e1fe9a4ff3182b65440c717733038))
* **bundle:** validate extended catalog-aware workflows ([#27](https://github.com/phdah/sql-semantic-protocol/issues/27)) ([291ec7a](https://github.com/phdah/sql-semantic-protocol/commit/291ec7aca76283446f55a24243aff3431123e067))
* **catalog:** add catalog-aware relation resolution ([#26](https://github.com/phdah/sql-semantic-protocol/issues/26)) ([6e7f2df](https://github.com/phdah/sql-semantic-protocol/commit/6e7f2df9c12f41245d9ec09fb2554c1b230617cf))
* **catalog:** use canonical source datatypes ([47b3689](https://github.com/phdah/sql-semantic-protocol/commit/47b368957655761009c5cb03648ecfd377bd22ae))
* **cli:** consume dbt manifest and catalog together ([8977ecf](https://github.com/phdah/sql-semantic-protocol/commit/8977ecf73a3c896ee1911280bae9930595ca319f))
* **cli:** emit deterministic protocol JSON ([#8](https://github.com/phdah/sql-semantic-protocol/issues/8)) ([e9aa556](https://github.com/phdah/sql-semantic-protocol/commit/e9aa55621f292e8479f7fe8452a7149f01a22eaa))
* compose semantics across transformation layers ([#15](https://github.com/phdah/sql-semantic-protocol/issues/15)) ([17388b5](https://github.com/phdah/sql-semantic-protocol/commit/17388b5ec176d9c7380e655fe9caff88a22a2f21))
* **dbt:** add manifest adapter ([#28](https://github.com/phdah/sql-semantic-protocol/issues/28)) ([b6e3910](https://github.com/phdah/sql-semantic-protocol/commit/b6e3910a02639e47ce61ae64c278f9cd812b10f5))
* **dbt:** combine manifest and catalog semantics ([7addf65](https://github.com/phdah/sql-semantic-protocol/commit/7addf65307f001383b73c6556d71423d8bbf7e7e))
* **dbt:** model catalog artifacts ([7a82faa](https://github.com/phdah/sql-semantic-protocol/commit/7a82faad37746443c3805e6f9b5a285ee9beaf58))
* **dbt:** parse catalog artifacts ([5e11921](https://github.com/phdah/sql-semantic-protocol/commit/5e11921f0deee66921acbba2c6209975e4693592))
* **emission:** emit typed source schemas ([3f68a50](https://github.com/phdah/sql-semantic-protocol/commit/3f68a50193eb1ad1d1817bb9c80bd56827e4d3bc))
* **emission:** serialize canonical source datatypes ([d00faae](https://github.com/phdah/sql-semantic-protocol/commit/d00faae610ac931738c8b6d97c86a8d5354004c4))
* keep complete outcomes with terminal classification ([#16](https://github.com/phdah/sql-semantic-protocol/issues/16)) ([04f7645](https://github.com/phdah/sql-semantic-protocol/commit/04f7645642985b5a8ffb02ff65f6eef86d42ceeb))
* **manifest:** add declarative analysis manifests ([#24](https://github.com/phdah/sql-semantic-protocol/issues/24)) ([3367685](https://github.com/phdah/sql-semantic-protocol/commit/3367685d1a773dbd72dfa11b124ef9135071dd2f))
* **protocol:** add typed source schema metadata ([60a98ab](https://github.com/phdah/sql-semantic-protocol/commit/60a98ab9270d513b80c384bc175309483fab37de))
* **protocol:** define multi-query composition contract ([#11](https://github.com/phdah/sql-semantic-protocol/issues/11)) ([e29d2f5](https://github.com/phdah/sql-semantic-protocol/commit/e29d2f5dee65a648608cd039573e513fd8c84c96))
* **protocol:** define typed schemas and complete dbt adapter ([1fd61d2](https://github.com/phdah/sql-semantic-protocol/commit/1fd61d25ec94d61a8966c171108836a3acac642c))
* **protocol:** define v0 json contract ([#1](https://github.com/phdah/sql-semantic-protocol/issues/1)) ([526fc96](https://github.com/phdah/sql-semantic-protocol/commit/526fc9682e24eacd4a86b46d07973f70add44026))
* **protocol:** keep source scalar types extensible ([41bd250](https://github.com/phdah/sql-semantic-protocol/commit/41bd2501bca430d7c6236d0b395cf726b3d0057c))
* **protocol:** normalize dialect datatypes ([a4d643d](https://github.com/phdah/sql-semantic-protocol/commit/a4d643d7e0ffb370c223a481ef2a0a719a2d8775))
* **schema:** define canonical source datatypes ([2ff3727](https://github.com/phdah/sql-semantic-protocol/commit/2ff3727663fe00a739aeba1dc2d0ab86608f1815))
* **schema:** define source schema metadata ([c2158f3](https://github.com/phdah/sql-semantic-protocol/commit/c2158f3d4ae6c60a8f247fe425414c38d262f5f0))
* **schema:** represent partial relation schemas ([11cf16c](https://github.com/phdah/sql-semantic-protocol/commit/11cf16c22c33aa524ce2c9e995649b743246b5d8))


### Bug Fixes

* **api:** satisfy dialect lookup lint ([51811f8](https://github.com/phdah/sql-semantic-protocol/commit/51811f8b03d9ec0d841d3c5e023a3e2536bf25bd))
* **cli:** map dbt artifact parsing errors ([a0af04b](https://github.com/phdah/sql-semantic-protocol/commit/a0af04b292d8e51ef1573ada03b5a95fe04e7a01))
* **dbt:** deduplicate shared physical catalog relations ([c7e4454](https://github.com/phdah/sql-semantic-protocol/commit/c7e44540fa6f6553673ad0a4aa3cf42868bbdf39))
* **test:** use owned structured field names ([33d84e9](https://github.com/phdah/sql-semantic-protocol/commit/33d84e945aa3d52ff99c993ffb3b48fdce341e19))

## Changelog

Release Please maintains this file from Conventional Commits.
