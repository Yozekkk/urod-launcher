//! Physical memory and a conservative Minecraft heap limit.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct MemoryBudget {
	pub physical_mb: Option<u32>,
	pub maximum_mb: u32,
}

pub fn memory_budget() -> MemoryBudget {
	let physical_mb = physical_memory_mb();
	let maximum_mb = physical_mb.map_or(4096, game_memory_limit_mb);
	MemoryBudget {
		physical_mb,
		maximum_mb,
	}
}

fn game_memory_limit_mb(physical_mb: u32) -> u32 {
	let reserved = (physical_mb / 4).max(2048);
	physical_mb
		.saturating_sub(reserved)
		.clamp(512, 32768)
		.div_euclid(256)
		* 256
}

#[cfg(windows)]
pub fn physical_memory_mb() -> Option<u32> {
	unsafe extern "system" {
		fn GetPhysicallyInstalledSystemMemory(total_memory_in_kilobytes: *mut u64) -> i32;
	}
	let mut kib = 0;
	(unsafe { GetPhysicallyInstalledSystemMemory(&mut kib) } != 0)
		.then(|| u32::try_from(kib / 1024).ok())
		.flatten()
		.filter(|mb| *mb >= 512)
}

#[cfg(target_os = "linux")]
pub fn physical_memory_mb() -> Option<u32> {
	std::fs::read_to_string("/proc/meminfo")
		.ok()?
		.lines()
		.find_map(|line| line.strip_prefix("MemTotal:"))?
		.split_whitespace()
		.next()?
		.parse::<u64>()
		.ok()
		.and_then(|kib| u32::try_from(kib / 1024).ok())
		.filter(|mb| *mb >= 512)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn physical_memory_mb() -> Option<u32> {
	None
}

#[cfg(test)]
mod tests {
	#[test]
	fn reserves_memory_for_windows_and_limits_large_machines() {
		assert_eq!(super::game_memory_limit_mb(16 * 1024), 12 * 1024);
		assert_eq!(super::game_memory_limit_mb(8 * 1024), 6 * 1024);
		assert_eq!(super::game_memory_limit_mb(64 * 1024), 32 * 1024);
	}
}
