# crunk tickets: ULID map

> **Status:** draft | **Owner:** crunk | **Decisions:** none | **Audience:** contributor

Filed 2026-12-22 on the frob-tickets ledger. Handle is the last 7 characters of the ULID prefixed with ~. Source: synthesis.md section 4; reconciliation in section 6.

| key | ulid | type | points | parent | title |
|---|---|---|---|---|---|
| E1 | 01MAG7PFHP65E2X5GP4C6BX3FY | epic | - | - | Build the crunk rule substrate (E1) |
| E2 | 01MAG7PPV3HTM9WEDP98TTVV88 | epic | - | - | Ship the crunk floor and craft rules (E2) |
| E3 | 01MAG7PR3F5JQ1GBNHFE0FVVPZ | epic | - | - | Add charm and voice rules to crunk (E3) |
| E4 | 01MAG7PS4YKM4A5F1EQ9MPPJFE | epic | - | - | Build the crunk agent surface (E4) |
| E5 | 01MAG7PT6HR1KSFBDX9PP5A0CS | epic | - | - | Build the crunk supply pack and networked tier (E5) |
| E6 | 01MAG7PV8Y9ANBWJRYDW7YHYY3 | epic | - | - | Build crunk renderers, oracles and companions (E6) |
| E7 | 01MAG7PWHJ7D7FMRXZRA0VA48Z | epic | - | - | Build crunk evidence and eval harness (E7) |
| DOCS | 01MAG7PY3WA8GQ114WQ77481EF | task | 2 | E7 | Commit the crunk research docs and reconciliation |
| W1 | 01MAG7RC2RTMJQ5GER4T8JE20M | task | 3 | E1 | Add the crunk rule-metadata struct and registry |
| W2 | 01MAG7RDCPDZH8V03AJW4H2Z2Y | task | 3 | E1 | Add the META001 lint blocking weak-evidence gates |
| W3 | 01MAG7REJP7XZTYY7C0CQB4PRH | task | 3 | E1 | Enforce the floor so profiles cannot relax it |
| W4 | 01MAG7RGB30SV4AJ5F8WE914SW | task | 3 | E1 | Add the versioned expiring data-file loader |
| W5 | 01MAG7RHR0W7D1PM31M1GYFSF2 | task | 2 | E1 | Add the META003 message lint |
| W6 | 01MAG7RJWB7W2PSFX48CWZFERM | task | 2 | E1 | Register new crunk rule families in the phase profiles |
| W7 | 01MAG7RMFM7E7XW2GVYN5ERSPK | story | 5 | E2 | Fail undersized targets and missing language in crunk |
| W8 | 01MAG7RNN8G11QAADS5F1K8G1Z | story | 5 | E2 | Require reduced-motion handling for animation in crunk |
| W9 | 01MAG7RPRV4A9199BQM79PZZ9K | story | 3 | E2 | Fail unlabeled inputs and dead internal links in crunk |
| W10 | 01MAG7RR9QNXTGH4EFP2JSD5RA | story | 3 | E2 | Check empty slots, proof claims and tabular numerals in crunk |
| W11 | 01MAG7RSEWWY35H1CSFEDQ6MZY | task | 2 | E2 | Write rule pages and mdtests for the eight M1 rules |
| W12 | 01MAG7RTR0ZNT2K3YVBP0GE6H6 | task | 3 | E7 | Build the seeded-defect corpus harness for crunk rules |
| W13 | 01MAG7RWFMBYDF1TZGV13H07SF | task | 2 | E7 | Seed the known-good gallery of five references |
| W14 | 01MAG7RXSC9DAEB3WG95CBPE36 | chore | 2 | E7 | Print evidence grade, tier and data freshness in crunk explain |
| W15 | 01MAG7RZ01MKF67PR4EMNCEFT7 | chore | 2 | E7 | Update crunk quickstart and tutorial with the four-layer model |
| W16 | 01MAG7S0A6F9FE67E55H9PHX4R | story | 5 | E2 | Complete the floor accessibility rules in crunk |
| W17 | 01MAG7S1GDV7K8E0WC1JFG1VCJ | story | 5 | E2 | Add form craft rules to crunk |
| W18 | 01MAG7S33FMP7ND3HNK6DZTBDN | story | 5 | E2 | Add motion, theme and platform craft rules to crunk |
| W19 | 01MAG7S4A07TBKTQZ6AWBN4AQ5 | task | 5 | E2 | Add the type, layout and token rule family |
| W20 | 01MAG7S5KD2E40F7CHKR12QXT1 | task | 5 | E2 | Triage and file the remaining craft rules |
| W21 | 01MAG7S6R8E89SWDMQB5XMSVFB | task | 3 | E7 | Add corpus fixtures for all M2 rules |
| W22 | 01MAG7S876WSX7HW41N0HCHTH9 | chore | 2 | E7 | Document the never-relaxed set and profile relaxation table |
| W23 | 01MAG7S9EGEZPH47Y0PEH2QNMQ | story | 8 | E4 | Serve crunk to agents over MCP with sparse-first tools |
| W24 | 01MAG7SANA0CVH6GSNYA79Y4BC | task | 3 | E4 | Add the guidelines MCP resource and crunk next breadcrumbs |
| W25 | 01MAG7SC2A0FSVXM3HPAPA6QSA | story | 5 | E4 | Produce a review packet for VLM design review |
| W26 | 01MAG7SD6YV3D4QWDWMHAGTHS2 | task | 5 | E6 | Add the pinned offline T3 runner |
| W27 | 01MAG7SEMV2WXZQGH48BKY9ZAP | task | 3 | E6 | Add the resvg render path and CVD matrix oracle |
| W28 | 01MAG7SFXQTJAN9218X1FFP9MJ | task | 3 | E6 | Print required-unresolved and not_run per rule without a single score |
| W29 | 01MAG7SH5K9TRRA4W65NG1E3VK | chore | 3 | E6 | Spike the Servo and Blitz parity oracle |
| W30 | 01MAG7SJHMSMXGHTEYHX8Z0Y8J | task | 3 | E6 | Ingest Storybook manifests and trial Penpot and Figma import |
| W31 | 01MAG7SMMNFJV93N8YX12T3NNH | chore | 2 | E4 | Write agent guideline text for MCP usage and tutorial mode |
| W32 | 01MAG7SNT5QFG8J6SH9MFFK9XN | story | 5 | E3 | Declare positive design requirements in crunk profiles |
| W33 | 01MAG7SPZVZQ43TC31ZHRJ7SKG | story | 5 | E3 | Tag copy keys with tone for voice checks |
| W34 | 01MAG7SRGE15SWMEYW0E7B3KA2 | task | 5 | E3 | Add the SLOP030-034 rules with expiring word data |
| W35 | 01MAG7SSMXYQ8D57NDVDZ2C5VQ | task | 3 | E3 | Add the autoplay budget, playful-tone guardrail and grid rules |
| W36 | 01MAG7STY8DFDMH2B8CTPS0A58 | task | 3 | E3 | Add a distinctiveness profile preset |
| W37 | 01MAG7SW4F2VXVGZWEJV01439A | task | 5 | E7 | Build the regeneration A/B corpus |
| W38 | 01MAG7SX94K35R99CD644Z1GYV | chore | 2 | E7 | Write the tutorial chapter on making it yours |
| W39 | 01MAG7SYPH8WBJCXA9YJX1TS9T | task | 5 | E5 | Scaffold the crunk-supply crate |
| W40 | 01MAG7SZT6J23BDX1D49WT0FJ7 | story | 5 | E5 | Check security, consent, trust and legal facts offline |
| W41 | 01MAG7T0X4K11BB4N1R8NENMBB | task | 5 | E5 | Add the advisory networked T5 tier |
| W42 | 01MAG7T20M8QK6Y9Z60E6RGF9C | task | 3 | E5 | Add SEC004, THIRD001 and CARBON001 checks |
| W43 | 01MAG7T3ENMW3E672V87R0AG16 | chore | 2 | E5 | Verify SEC and DEP evidence at source and set grades |
| W44 | 01MAG7T4YJM0P88ABK9CAVZT1P | task | 5 | E6 | Add differential oracles for tokens and contrast |
| W45 | 01MAG7T61VAY63E6HBSZ6T6FKH | task | 3 | E6 | Add the Capsize metrics oracle and jsx-a11y ingest |
| W46 | 01MAG7T75D31G7W01BAAN1NPV3 | task | 5 | E7 | Run the promotion ladder for advisory rules |
| W47 | 01MAG7T88DX0EFZNFG3TEARA6H | task | 3 | E7 | Add the data-expiry CI job |
| W48 | 01MAG7T9AZRPJADNSC4683MC69 | chore | 2 | E7 | Write the Claude Design interop doc and refresh the rule docs index |
