# Skills used for Windows adaptation

Checked 2026-12-04 with `git ls-remote <repository> HEAD`. Every requested repository was reachable. A reachable repository was not treated as proof that any particular Skill exists.

| Source                                   | HEAD                                       | Installed                                                                  |
| ---------------------------------------- | ------------------------------------------ | -------------------------------------------------------------------------- |
| actionbook/rust-skills                   | `5c40d3ad785193231b7d0dbfb8e1eb447e5edd94` | `m02-resource`, `m06-error-handling`, `m07-concurrency`, `m10-performance` |
| full-stack-skills/rust-skills            | `b8a6af74af28ee86b8cbbbc3075cde0b31a5155e` | No; overlap with Actionbook/local Skills                                   |
| ruicore/codex-skills                     | `085e8957068bd0bed328faae9ac52aee24327fdf` | No                                                                         |
| obra/superpowers                         | `22f0b463e7a5e579904dd6211a520321035526f7` | No                                                                         |
| pinkpixel-dev/tauri-skills               | `99697aa3006bec7d65bb2a8f8be0d294407186da` | No; local Tauri Skill already present                                      |
| nathankim0/clean-architecture-skills     | `e27a49df1e6c4a832206c27a66e1ec28c6dac0ba` | No                                                                         |
| rewrite-rs/skills                        | `3401e9684565e101c8da6c196f66c01160f77c9a` | No                                                                         |
| massimodeluisa/rust-best-practices-skill | `0061c338c48baec1d08c8a5541f0b2698324cb86` | No                                                                         |
| openai/build-hours                       | `4e04a131b1f7123c699f8a2d3cb50ae2319d04ea` | No                                                                         |
| antfu/skills                             | `891e3274dce6202665d6ad8bf5c5e629c102f31f` | No; local Vue Skill already present                                        |
| openai/skills                            | `49f948faa9258a0c61caceaf225e179651397431` | No; bundled Skills already present                                         |

The four installed Skills are copied verbatim from the Actionbook commit into `.agents/skills`, a Codex project discovery location. Their `SKILL.md` files exist in that source. No third-party scripts were executed. Existing local `tauri`, `rust-cargo-build`, `rust-testing` and `vue` Skills remain available and were not duplicated. Skill instructions are advisory; the source tree and tests determine implementation.
