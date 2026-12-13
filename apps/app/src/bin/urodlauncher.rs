use urod_launcher::diagnostics;

use std::{
	io::{self, IsTerminal, Write},
	time::Duration,
};

#[cfg(windows)]
fn enable_ansi() -> bool {
	unsafe extern "system" {
		fn GetStdHandle(kind: u32) -> *mut std::ffi::c_void;
		fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
		fn SetConsoleMode(handle: *mut std::ffi::c_void, mode: u32) -> i32;
	}
	let handle = unsafe { GetStdHandle((-11i32) as u32) };
	let mut mode = 0;
	unsafe { GetConsoleMode(handle, &mut mode) != 0 && SetConsoleMode(handle, mode | 0x0004) != 0 }
}
#[cfg(not(windows))]
fn enable_ansi() -> bool {
	true
}

fn color_enabled() -> bool {
	io::stdout().is_terminal()
		&& std::env::var_os("NO_COLOR").is_none()
		&& std::env::var("TERM").ok().as_deref() != Some("dumb")
		&& enable_ansi()
}
fn rgb(hex: &str, background: bool) -> String {
	let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xAAAAAA);
	format!(
		"\x1b[{};2;{};{};{}m",
		if background { 48 } else { 38 },
		(value >> 16) & 255,
		(value >> 8) & 255,
		value & 255
	)
}
fn banner(mode: &str, color: bool) {
	let data = diagnostics::banner();
	for row in data["rows"].as_array().into_iter().flatten() {
		for segment in row.as_array().into_iter().flatten() {
			if color {
				print!(
					"{}{}",
					rgb(segment["fg"].as_str().unwrap_or("#AAAAAA"), false),
					segment["bg"]
						.as_str()
						.map(|value| rgb(value, true))
						.unwrap_or_else(|| "\x1b[49m".into())
				);
			}
			print!("{}", segment["text"].as_str().unwrap_or(""));
		}
		println!("{}", if color { "\x1b[0m" } else { "" });
		if color {
			std::thread::sleep(Duration::from_millis(12));
		}
	}
	let started = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
	println!(
		"UrodLauncher {} · {} / {} · {} · {started}",
		env!("CARGO_PKG_VERSION"),
		std::env::consts::OS,
		std::env::consts::ARCH,
		mode
	);
}
fn status_color(status: &str) -> &'static str {
	match status {
		"OK" | "SUCCESS" => "\x1b[32m",
		"WARNING" | "WARN" => "\x1b[33m",
		"ERROR" | "FATAL" => "\x1b[31m",
		_ => "\x1b[90m",
	}
}
fn print_report(report: &serde_json::Value, color: bool) {
	println!(
		"\nStatus: {}",
		report["overall_status"].as_str().unwrap_or("UNKNOWN")
	);
	println!(
		"OS: {} / {}",
		report["operating_system"]["name"]
			.as_str()
			.unwrap_or("unknown"),
		report["operating_system"]["architecture"]
			.as_str()
			.unwrap_or("unknown")
	);
	println!(
		"CPU: {}",
		report["hardware"]["cpu_model"]
			.as_str()
			.unwrap_or("unknown")
	);
	println!(
		"GPU: {}",
		report["hardware"]["gpu_model"]
			.as_str()
			.unwrap_or("unknown")
	);
	println!(
		"RAM: {} bytes",
		report["hardware"]["ram_bytes"]
			.as_u64()
			.map(|value| value.to_string())
			.unwrap_or_else(|| "unknown".into())
	);
	println!(
		"Instances: {}",
		report["instances"]["count"]
			.as_i64()
			.map(|value| value.to_string())
			.unwrap_or_else(|| "unknown".into())
	);
	println!(
		"Java runtimes: {}",
		report["java"]["runtimes"].as_array().map_or(0, Vec::len)
	);
	println!("\nDiagnostic checks:");
	for check in report["diagnostic_checks"].as_array().into_iter().flatten() {
		let status = check["status"].as_str().unwrap_or("UNKNOWN");
		let color_code = if color { status_color(status) } else { "" };
		let reset = if color { "\x1b[0m" } else { "" };
		println!(
			"  {color_code}[{status}]{reset} {} — {}",
			check["id"].as_str().unwrap_or("unknown"),
			check["detail"].as_str().unwrap_or("")
		);
	}
	if let Some(solutions) = report["recommended_solutions"].as_array() {
		if !solutions.is_empty() {
			println!("\nRecommendations:");
		}
		for solution in solutions {
			println!("  • {}", solution["action"].as_str().unwrap_or(""));
		}
	}
	println!("\nPossible causes are hypotheses. No files were modified.");
}
fn help() {
	println!("UrodLauncher {}", env!("CARGO_PKG_VERSION"));
	println!("  urodlauncher                 Start the graphical launcher");
	println!("  urodlauncher fixer           Read-only diagnostic report");
	println!("  urodlauncher fixer --json    Machine-readable AI-ready JSON");
	println!("  urodlauncher fixer --export  Save JSON in the current directory");
	println!("  urodlauncher logs            Show recent launcher events");
	println!("  urodlauncher logs --follow   Stream launcher events");
	println!("  urodlauncher --version       Print version");
	println!("  urodlauncher --help          Show this help");
}
#[cfg(windows)]
fn updated_user_path(value: &str, directory: &str, register: bool) -> String {
	let normalize = |segment: &str| {
		segment
			.trim()
			.trim_matches('"')
			.trim_end_matches(['\\', '/'])
			.replace('/', "\\")
			.to_ascii_lowercase()
	};
	let wanted = normalize(directory);
	let mut entries: Vec<String> = value
		.split(';')
		.filter(|entry| {
			let path = normalize(entry);
			!path.is_empty() && path != wanted && !path.ends_with("\\urodlauncher")
		})
		.map(str::to_owned)
		.collect();
	if register {
		entries.insert(0, directory.to_owned());
	}
	entries.join(";")
}
#[cfg(all(test, windows))]
mod path_tests {
	use super::updated_user_path;

	#[test]
	fn registration_prioritizes_current_launcher_and_removes_stale_entries() {
		let path =
			r"C:\Tools;C:\Old\UrodLauncher;C:\Users\Yozek\AppData\Local\UrodLauncher;C:\Tools";
		assert_eq!(
			updated_user_path(path, r"C:\Users\Yozek\AppData\Local\UrodLauncher", true),
			r"C:\Users\Yozek\AppData\Local\UrodLauncher;C:\Tools;C:\Tools"
		);
	}
}
#[cfg(windows)]
fn update_user_path(register: bool) -> io::Result<()> {
	use winreg::{
		RegKey, RegValue,
		enums::{HKEY_CURRENT_USER, REG_EXPAND_SZ, REG_SZ},
	};
	let directory = std::env::current_exe()?
		.parent()
		.ok_or_else(|| io::Error::other("CLI directory unavailable"))?
		.to_string_lossy()
		.to_string();
	let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey("Environment")?;
	let old = key.get_raw_value("Path").unwrap_or(RegValue {
		bytes: vec![0, 0],
		vtype: REG_EXPAND_SZ,
	});
	if old.vtype != REG_EXPAND_SZ && old.vtype != REG_SZ {
		return Err(io::Error::other("Unsupported user Path registry type"));
	}
	let units: Vec<u16> = old
		.bytes
		.chunks_exact(2)
		.map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
		.take_while(|unit| *unit != 0)
		.collect();
	let value = String::from_utf16_lossy(&units);
	let updated = updated_user_path(&value, &directory, register);
	if updated != value {
		let bytes = updated
			.encode_utf16()
			.chain(Some(0))
			.flat_map(u16::to_le_bytes)
			.collect();
		key.set_raw_value(
			"Path",
			&RegValue {
				bytes,
				vtype: old.vtype,
			},
		)?;
		unsafe extern "system" {
			fn SendMessageTimeoutW(
				window: isize,
				message: u32,
				wparam: usize,
				lparam: *const u16,
				flags: u32,
				timeout: u32,
				result: *mut usize,
			) -> isize;
		}
		let environment: Vec<u16> = "Environment".encode_utf16().chain(Some(0)).collect();
		let mut result = 0;
		let _ = unsafe {
			SendMessageTimeoutW(
				0xffff,
				0x001A,
				0,
				environment.as_ptr(),
				2,
				3000,
				&mut result,
			)
		};
	}
	Ok(())
}
fn print_events(after: u64, color: bool) -> u64 {
	let mut last = after;
	for event in diagnostics::recent_events(150)
		.into_iter()
		.filter(|event| event.id > after)
	{
		last = last.max(event.id);
		let color_code = if color {
			status_color(&event.level)
		} else {
			""
		};
		let reset = if color { "\x1b[0m" } else { "" };
		println!(
			"{} {color_code}[{}]{reset} {}: {}",
			event.timestamp_ms, event.level, event.source, event.message
		);
	}
	let _ = io::stdout().flush();
	last
}
#[tokio::main]
async fn main() {
	let args: Vec<_> = std::env::args().skip(1).collect();
	let color = color_enabled();
	match args.as_slice() {
		#[cfg(windows)]
		[argument] if argument == "--register-path" || argument == "--unregister-path" => {
			if let Err(error) = update_user_path(argument == "--register-path") {
				eprintln!("CLI PATH registration failed: {error}");
				std::process::exit(1);
			}
		}
		[] => {
			let gui = std::env::current_exe().ok().and_then(|path| {
				path.parent().map(|dir| {
					dir.join(if cfg!(windows) {
						"UrodLauncherApp.exe"
					} else {
						"UrodLauncherApp"
					})
				})
			});
			match gui
				.filter(|path| path.is_file())
				.and_then(|path| std::process::Command::new(path).spawn().ok())
			{
				Some(_) => {}
				None => {
					eprintln!("Graphical UrodLauncher executable not found beside CLI");
					std::process::exit(1);
				}
			}
		}
		[argument] if argument == "--version" => println!("{}", env!("CARGO_PKG_VERSION")),
		[argument] if argument == "--help" || argument == "-h" => help(),
		[command, option] if command == "fixer" && option == "--json" => {
			println!(
				"{}",
				serde_json::to_string_pretty(&diagnostics::report().await)
					.expect("diagnostic JSON")
			);
		}
		[command, option] if command == "fixer" && option == "--export" => {
			banner("fixer", color);
			let report = diagnostics::report().await;
			let name = format!(
				"UrodLauncher-Diagnostic-{}.json",
				chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")
			);
			let path = match std::env::current_dir() {
				Ok(directory) => directory.join(&name),
				Err(error) => {
					eprintln!("Export failed: cannot determine current directory: {error}");
					std::process::exit(1);
				}
			};
			let result = std::fs::OpenOptions::new()
				.write(true)
				.create_new(true)
				.open(&path)
				.and_then(|mut file| {
					file.write_all(
						serde_json::to_string_pretty(&report)
							.expect("diagnostic JSON")
							.as_bytes(),
					)
				});
			match result {
				Ok(()) => println!(
					"JSON report was successfully created.\nFile: {name}\nPath: {}",
					path.display()
				),
				Err(error) => {
					eprintln!("Export failed: {error}");
					std::process::exit(1);
				}
			}
		}
		[command] if command == "fixer" => {
			banner("fixer", color);
			print_report(&diagnostics::report().await, color);
		}
		[command] if command == "logs" => {
			banner("logs", color);
			print_events(0, color);
		}
		[command, option] if command == "logs" && option == "--follow" => {
			banner("logs --follow", color);
			let mut last = print_events(0, color);
			loop {
				std::thread::sleep(Duration::from_millis(500));
				last = print_events(last, color);
			}
		}
		_ => {
			help();
			std::process::exit(2);
		}
	}
}
