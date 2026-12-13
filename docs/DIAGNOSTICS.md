# Diagnostics and command line

UrodLauncher stores structured JSONL events in its own local app data directory under `diagnostics/`. The writer uses a bounded queue and keeps 500 recent events in memory. `events.log` rotates at 2 MiB through five older files. The GUI reads the same events through a local-only Tauri command. The Debug Console can filter, clear its display, copy, and export events without deleting the stored history. Copy uses the native clipboard plugin with write-only permission for the main window.

The standalone `urodlauncher` console binary is packaged beside the graphical binary. The Windows NSIS installer adds its directory to the current user's PATH, and MSI adds it to the machine PATH. A newly opened PowerShell or CMD session sees the change. The graphical binary is `UrodLauncherApp.exe`, so Windows can distinguish it from the case-insensitive CLI name. The GUI does not acquire a console window during normal desktop launch.

| Command | Result |
| --- | --- |
| `urodlauncher` | Start the graphical launcher |
| `urodlauncher --version` | Print the package version |
| `urodlauncher --help` | List commands |
| `urodlauncher logs` | Print recent structured events |
| `urodlauncher logs --follow` | Continue printing new events |
| `urodlauncher fixer` | Print a human-readable, read-only report |
| `urodlauncher fixer --json` | Print only AI-ready JSON |
| `urodlauncher fixer --export` | Save JSON in the current directory |

`fixer` does not require the GUI or an internet connection to run. The network check can time out and reports WARNING while offline. The JSON schema version is `1.0.0`; its top-level keys are `schema_version`, `launcher`, `operating_system`, `hardware`, `java`, `environment`, `instances`, `filesystem`, `network`, `recent_events`, `recent_errors`, `crash_reports`, `diagnostic_checks`, `possible_causes`, `recommended_solutions`, and `overall_status`. Status values are OK, WARNING, ERROR, and UNKNOWN. Possible causes are hypotheses.

The report reads the launcher database in read-only mode. It never writes to the game directory or database. The GUI log and report commands expose only static event descriptions, sanitized process messages, status values, and redacted events. Authentication tokens, cookies, passwords, API keys, email addresses, and home paths are scrubbed before writing; raw game log lines are sanitized before display. No report is uploaded automatically. A copied or exported report is under the user's control.

The banner source is `shared/ascii-banner.json`, generated from the supplied HTML reference by `scripts/import-ascii-banner.mjs`. It contains the original character rows and foreground/background colors plus a compact text layout. The GUI renders characters as Vue spans; the CLI emits ANSI True Color when available and plain text otherwise.
