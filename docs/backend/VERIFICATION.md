> Актуальные результаты этапа 2: [STAGE2.md](STAGE2.md). Ниже сохранены команды и исторические результаты этапа 1.
> Выполнять Cargo последовательно. Для release и Rust Analyzer установить TAURI_CONFIG с frontendDist, указывающим на существующую сборку assets. В этапе 2 использовалась неизменённая копия frontend вне репозитория: /tmp/urod-stage2-assets/apps/app-frontend/dist. После очистки /tmp её потребуется восстановить. rust-analyzer.toml не является доказательством успешной CLI диагностики без assets.

# Воспроизведение проверок

Из корня репозитория запускать команды через локальное окружение:

```bash
'../Skills and Readme/tools/enter.sh' --run 'cargo test --locked --workspace --no-default-features'
```

Остальные команды внутри этого окружения:

```bash
cargo check --locked --workspace --all-targets --no-default-features
cargo fmt --package urod-launcher --package urod-app-lib --package urod-launcher-core --check
cargo clippy --locked --workspace --all-targets --no-default-features --no-deps -- -D warnings
cargo nextest run --locked --workspace --no-default-features
cargo expand -p urod-launcher --bin urod-launcher --no-default-features
cargo llvm-cov -p urod-app-lib -p urod-launcher-core --locked --summary-only
cargo mutants -p urod-app-lib --file packages/app-lib/src/session.rs --re 'replace != with ==' --copy-target true --timeout 180 --output /tmp/urod-mutants
cargo test --locked -p urod-launcher-core benchmark_instance_listing -- --ignored --nocapture
cargo deny check advisories
rust-analyzer diagnostics . --severity error
cargo run --locked -p urod-app-lib --example auth_probe
cargo test --locked -p urod-app-lib native_credential_roundtrip_and_delete_without_real_account_tokens -- --ignored --nocapture
```

Последние две команды требуют сети или доступного native keyring соответственно. Тест keyring использует временные тестовые данные. Полный пользовательский вход не выполнялся. Mutants output directory при повторном запуске следует выбирать новый, чтобы сохранить предыдущие результаты.

Логи конкретного прогона (успехи и ошибки сохранены без переименования статуса):

- [baseline.log](evidence/baseline.log)
- [app-baseline.log](evidence/app-baseline.log)
- [regression-red.log](evidence/regression-red.log)
- [test.log](evidence/test.log)
- [nextest.log](evidence/nextest.log)
- [check.log](evidence/check.log)
- [clippy.log](evidence/clippy.log)
- [benchmark.log](evidence/benchmark.log)
- [expand.log](evidence/expand.log)
- [mutants.log](evidence/mutants.log)
- [oauth-initiation.log](evidence/oauth-initiation.log)
- [vault.log](evidence/vault.log)
- [coverage.log](evidence/coverage.log)
- [deny-before.log](evidence/deny-before.log)
- [deny-after.log](evidence/deny-after.log)
- [rust-analyzer.log](evidence/rust-analyzer.log)

Интерпретация результатов и ограничения: [REPORT.md](REPORT.md).
