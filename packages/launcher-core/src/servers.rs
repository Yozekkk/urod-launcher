//! Multiplayer server list of an instance and the status request that the game itself uses.
use crate::{
	Engine, Error, Result,
	files::unsafe_link,
	nbt::{COMPOUND, LIST, Nbt, STRING},
};
use serde::Serialize;
use std::{
	path::{Path, PathBuf},
	time::{Duration, Instant},
};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_SERVERS: usize = 500;
const MAX_STATUS_BYTES: usize = 1024 * 1024;
const MAX_ICON_LENGTH: usize = 256 * 1024;
const MAX_DEPTH: usize = 32;
const PING_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Server {
	pub index: usize,
	pub name: String,
	pub address: String,
	pub icon: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ServerStatus {
	pub online: Option<u64>,
	pub max: Option<u64>,
	pub motd: String,
	pub version: Option<String>,
	pub latency_ms: u64,
}

/// NBT value that keeps every tag it does not need as raw bytes, so rewriting the file does not
/// lose fields added by the game or by mods.
#[derive(Clone, Debug, PartialEq)]
enum Value {
	Raw(Vec<u8>),
	List(u8, Vec<Value>),
	Compound(Vec<Entry>),
}
#[derive(Clone, Debug, PartialEq)]
struct Entry {
	tag: u8,
	name: String,
	value: Value,
}

fn read_value(nbt: &mut Nbt, tag: u8, depth: usize) -> Option<Value> {
	if depth > MAX_DEPTH {
		return None;
	}
	Some(match tag {
		COMPOUND => {
			let mut entries = Vec::new();
			loop {
				let tag = nbt.byte()?;
				if tag == 0 {
					break Value::Compound(entries);
				}
				let name = nbt.string()?;
				let value = read_value(nbt, tag, depth + 1)?;
				entries.push(Entry { tag, name, value });
			}
		}
		LIST => {
			let item = nbt.byte()?;
			let count = nbt.length()?;
			let mut values = Vec::new();
			if item != 0 {
				for _ in 0..count {
					values.push(read_value(nbt, item, depth + 1)?);
				}
			}
			Value::List(item, values)
		}
		_ => {
			let before = nbt.0;
			nbt.skip(tag, depth)?;
			Value::Raw(before[..before.len() - nbt.0.len()].to_vec())
		}
	})
}
fn write_value(out: &mut Vec<u8>, value: &Value) -> Result<()> {
	match value {
		Value::Raw(bytes) => out.extend(bytes),
		Value::List(tag, values) => {
			out.push(if values.is_empty() { 0 } else { *tag });
			let count = i32::try_from(values.len())
				.map_err(|_| Error::Invalid("слишком длинный список серверов".into()))?;
			out.extend(count.to_be_bytes());
			for value in values {
				write_value(out, value)?;
			}
		}
		Value::Compound(entries) => {
			for entry in entries {
				out.push(entry.tag);
				out.extend(text(&entry.name)?);
				write_value(out, &entry.value)?;
			}
			out.push(0);
		}
	}
	Ok(())
}
/// Java writes characters outside the basic plane as two three-byte surrogates.
fn text(value: &str) -> Result<Vec<u8>> {
	let mut bytes = Vec::new();
	for character in value.chars() {
		if character == '\0' {
			bytes.extend([0xc0, 0x80]);
		} else if u32::from(character) > 0xffff {
			for unit in character.encode_utf16(&mut [0; 2]) {
				bytes.extend([
					0xe0 | (*unit >> 12) as u8,
					0x80 | ((*unit >> 6) & 0x3f) as u8,
					0x80 | (*unit & 0x3f) as u8,
				]);
			}
		} else {
			bytes.extend(character.encode_utf8(&mut [0; 4]).as_bytes());
		}
	}
	let length = u16::try_from(bytes.len())
		.map_err(|_| Error::Invalid("слишком длинный текст в списке серверов".into()))?;
	let mut out = length.to_be_bytes().to_vec();
	out.extend(bytes);
	Ok(out)
}
fn damaged() -> Error {
	Error::Invalid("файл servers.dat повреждён, он оставлен без изменений".into())
}
fn field(entries: &[Entry], name: &str) -> Option<String> {
	entries
		.iter()
		.find(|entry| entry.name == name && entry.tag == STRING)
		.and_then(|entry| match &entry.value {
			Value::Raw(bytes) => Nbt(bytes).string(),
			_ => None,
		})
}

/// The root compound of `servers.dat`. A missing file is an empty list.
struct ServerFile(Vec<Entry>);
impl ServerFile {
	fn parse(bytes: &[u8]) -> Option<Self> {
		let mut nbt = Nbt(bytes);
		if nbt.byte()? != COMPOUND {
			return None;
		}
		nbt.string()?;
		match read_value(&mut nbt, COMPOUND, 0)? {
			Value::Compound(entries) => Some(Self(entries)),
			_ => None,
		}
	}
	fn read(path: &Path) -> Result<Self> {
		if unsafe_link(path) {
			return Err(Error::Invalid("linked servers.dat".into()));
		}
		match std::fs::metadata(path) {
			Ok(metadata) if metadata.len() > MAX_FILE_BYTES => return Err(damaged()),
			Ok(_) => {}
			Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
				return Ok(Self(Vec::new()));
			}
			Err(error) => return Err(error.into()),
		}
		Self::parse(&std::fs::read(path)?).ok_or_else(damaged)
	}
	fn bytes(self) -> Result<Vec<u8>> {
		let mut out = vec![COMPOUND, 0, 0];
		write_value(&mut out, &Value::Compound(self.0))?;
		Ok(out)
	}
	fn write(self, path: &Path) -> Result<()> {
		let temporary = path.with_extension("dat_urod");
		std::fs::write(&temporary, self.bytes()?)?;
		std::fs::rename(temporary, path)?;
		Ok(())
	}
	fn values(&mut self) -> Result<&mut Vec<Value>> {
		let position = match self.0.iter().position(|entry| entry.name == "servers") {
			Some(position) => position,
			None => {
				self.0.push(Entry {
					tag: LIST,
					name: "servers".into(),
					value: Value::List(COMPOUND, Vec::new()),
				});
				self.0.len() - 1
			}
		};
		match &mut self.0[position].value {
			Value::List(tag, values) if *tag == COMPOUND || values.is_empty() => {
				*tag = COMPOUND;
				Ok(values)
			}
			_ => Err(damaged()),
		}
	}
	fn list(&mut self) -> Result<Vec<Server>> {
		Ok(self
			.values()?
			.iter()
			.take(MAX_SERVERS)
			.enumerate()
			.filter_map(|(index, value)| {
				let Value::Compound(entries) = value else {
					return None;
				};
				let address = field(entries, "ip")?;
				Some(Server {
					index,
					name: field(entries, "name").unwrap_or_else(|| address.clone()),
					address,
					icon: field(entries, "icon")
						.filter(|icon| {
							icon.len() <= MAX_ICON_LENGTH
								&& icon.bytes().all(|byte| {
									byte.is_ascii_alphanumeric()
										|| matches!(byte, b'+' | b'/' | b'=')
								})
						})
						.map(|icon| format!("data:image/png;base64,{icon}")),
				})
			})
			.collect())
	}
}

/// Splits `host`, `host:port` and `[ipv6]:port`. The port defaults to 25565.
pub(crate) fn parse_address(address: &str) -> Result<(String, u16)> {
	let invalid = || Error::Invalid("неверный адрес сервера".into());
	let address = address.trim();
	let (host, port) = if let Some(rest) = address.strip_prefix('[') {
		let (host, rest) = rest.split_once(']').ok_or_else(invalid)?;
		host.parse::<std::net::Ipv6Addr>().map_err(|_| invalid())?;
		(
			host,
			rest.strip_prefix(':')
				.or(rest.is_empty().then_some("25565")),
		)
	} else {
		match address.rsplit_once(':') {
			Some((host, port)) => (host, Some(port)),
			None => (address, Some("25565")),
		}
	};
	let port = port
		.and_then(|port| port.parse::<u16>().ok())
		.filter(|port| *port > 0)
		.ok_or_else(invalid)?;
	let ipv6 = address.starts_with('[');
	if host.is_empty()
		|| host.len() > 253
		|| host.starts_with('-')
		|| (!ipv6
			&& !host
				.chars()
				.all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
	{
		return Err(invalid());
	}
	Ok((host.into(), port))
}

impl Engine {
	async fn server_file(&self, instance_id: &str) -> Result<PathBuf> {
		Ok(PathBuf::from(self.instance(instance_id).await?.directory).join("servers.dat"))
	}
	pub async fn servers(&self, instance_id: &str) -> Result<Vec<Server>> {
		ServerFile::read(&self.server_file(instance_id).await?)?.list()
	}
	pub async fn add_server(
		&self,
		instance_id: &str,
		name: &str,
		address: &str,
	) -> Result<Vec<Server>> {
		let (name, address) = (name.trim(), address.trim());
		parse_address(address)?;
		if name.chars().count() > 80 || name.contains(char::is_control) {
			return Err(Error::Invalid("неверное название сервера".into()));
		}
		let _guard = self.mutation.lock().await;
		// The running game keeps its own copy of the list and would overwrite this change.
		self.ensure_stopped(instance_id).await?;
		let path = self.server_file(instance_id).await?;
		let mut file = ServerFile::read(&path)?;
		let servers = file.values()?;
		if servers.len() >= MAX_SERVERS {
			return Err(Error::Invalid("в списке слишком много серверов".into()));
		}
		let string = |name: &str, value: &str| -> Result<Entry> {
			Ok(Entry {
				tag: STRING,
				name: name.into(),
				value: Value::Raw(text(value)?),
			})
		};
		servers.push(Value::Compound(vec![
			string("name", if name.is_empty() { address } else { name })?,
			string("ip", address)?,
		]));
		file.write(&path)?;
		self.servers(instance_id).await
	}
	/// The address is repeated by the caller, so a list changed meanwhile never loses another entry.
	pub async fn remove_server(
		&self,
		instance_id: &str,
		index: usize,
		address: &str,
	) -> Result<Vec<Server>> {
		let _guard = self.mutation.lock().await;
		self.ensure_stopped(instance_id).await?;
		let path = self.server_file(instance_id).await?;
		let mut file = ServerFile::read(&path)?;
		if !file
			.list()?
			.iter()
			.any(|server| server.index == index && server.address == address)
		{
			return Err(Error::Invalid(
				"список серверов изменился, обновите его".into(),
			));
		}
		file.values()?.remove(index);
		file.write(&path)?;
		self.servers(instance_id).await
	}
}

/// Asks a server for its status with the protocol of the multiplayer screen (Minecraft 1.7+).
/// DNS SRV records are not resolved: the address must lead to the server itself.
pub async fn ping_server(address: &str) -> Result<ServerStatus> {
	let (host, port) = parse_address(address)?;
	tokio::time::timeout(PING_TIMEOUT, status(&host, port))
		.await
		.map_err(|_| Error::Invalid("сервер не ответил вовремя".into()))?
		.map_err(|error| match error {
			Error::Io(_) => Error::Invalid("сервер не отвечает".into()),
			other => other,
		})
}

async fn status(host: &str, port: u16) -> Result<ServerStatus> {
	let mut stream = tokio::net::TcpStream::connect((host, port)).await?;
	let mut handshake = vec![0];
	// -1 asks for the status without claiming a game version.
	write_varint(&mut handshake, -1);
	write_varint(&mut handshake, host.len() as i32);
	handshake.extend(host.as_bytes());
	handshake.extend(port.to_be_bytes());
	write_varint(&mut handshake, 1);
	let mut request = Vec::new();
	write_varint(&mut request, handshake.len() as i32);
	request.extend(handshake);
	request.extend([1, 0]);
	let started = Instant::now();
	stream.write_all(&request).await?;
	let length = read_varint(&mut stream).await?;
	let latency_ms = started.elapsed().as_millis() as u64;
	let invalid = || Error::Invalid("сервер прислал непонятный ответ".into());
	let length = usize::try_from(length)
		.ok()
		.filter(|length| *length <= MAX_STATUS_BYTES)
		.ok_or_else(invalid)?;
	let mut packet = vec![0; length];
	stream.read_exact(&mut packet).await?;
	let mut packet = packet.as_slice();
	if read_varint(&mut packet).await? != 0 {
		return Err(invalid());
	}
	let length = usize::try_from(read_varint(&mut packet).await?).map_err(|_| invalid())?;
	let json = packet.get(..length).ok_or_else(invalid)?;
	let json: serde_json::Value = serde_json::from_slice(json).map_err(|_| invalid())?;
	let mut motd = String::new();
	plain_text(&json["description"], 0, &mut motd);
	Ok(ServerStatus {
		online: json["players"]["online"].as_u64(),
		max: json["players"]["max"].as_u64(),
		motd: clean(&motd, 300),
		version: json["version"]["name"].as_str().map(|name| clean(name, 80)),
		latency_ms,
	})
}
fn write_varint(out: &mut Vec<u8>, value: i32) {
	let mut value = value as u32;
	while value > 0x7f {
		out.push((value & 0x7f) as u8 | 0x80);
		value >>= 7;
	}
	out.push(value as u8);
}
async fn read_varint(input: &mut (impl AsyncRead + Unpin)) -> Result<i32> {
	let mut value = 0_u32;
	for shift in (0..35).step_by(7) {
		let byte = input.read_u8().await?;
		value |= u32::from(byte & 0x7f) << shift;
		if byte & 0x80 == 0 {
			return Ok(value as i32);
		}
	}
	Err(Error::Invalid("сервер прислал непонятный ответ".into()))
}
fn plain_text(value: &serde_json::Value, depth: usize, out: &mut String) {
	if depth > MAX_DEPTH || out.len() > 4096 {
		return;
	}
	match value {
		serde_json::Value::String(text) => out.push_str(text),
		serde_json::Value::Array(parts) => {
			for part in parts {
				plain_text(part, depth + 1, out);
			}
		}
		serde_json::Value::Object(object) => {
			for key in ["text", "extra"] {
				if let Some(value) = object.get(key) {
					plain_text(value, depth + 1, out);
				}
			}
		}
		_ => {}
	}
}
/// Removes `§` colour codes and repeated spaces.
fn clean(input: &str, limit: usize) -> String {
	let mut characters = input.chars();
	let mut out = String::new();
	while let Some(character) = characters.next() {
		if character == '§' {
			characters.next();
		} else {
			out.push(character);
		}
	}
	out.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
		.chars()
		.take(limit)
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn fixture() -> Vec<u8> {
		let entry = |name: &str, value: &str| Entry {
			tag: STRING,
			name: name.into(),
			value: Value::Raw(text(value).unwrap()),
		};
		ServerFile(vec![
			Entry {
				tag: LIST,
				name: "servers".into(),
				value: Value::List(
					COMPOUND,
					vec![Value::Compound(vec![
						entry("name", "Дом"),
						entry("ip", "example.org"),
						// Fields of the game that the launcher does not know.
						Entry {
							tag: 1,
							name: "acceptTextures".into(),
							value: Value::Raw(vec![1]),
						},
					])],
				),
			},
			Entry {
				tag: 11,
				name: "modData".into(),
				value: Value::Raw(vec![0, 0, 0, 1, 1, 2, 3, 4]),
			},
		])
		.bytes()
		.unwrap()
	}

	#[test]
	fn rewriting_keeps_unknown_tags_and_damage_is_refused() {
		let bytes = fixture();
		assert_eq!(ServerFile::parse(&bytes).unwrap().bytes().unwrap(), bytes);
		for end in 0..bytes.len() {
			assert!(ServerFile::parse(&bytes[..end]).is_none());
		}
		let directory = tempfile::tempdir().unwrap();
		let path = directory.path().join("servers.dat");
		std::fs::write(&path, b"broken").unwrap();
		assert!(ServerFile::read(&path).is_err());
		assert_eq!(std::fs::read(&path).unwrap(), b"broken");
	}

	#[test]
	fn addresses_are_split_and_checked() {
		assert_eq!(
			parse_address("example.org").unwrap(),
			("example.org".into(), 25565)
		);
		assert_eq!(
			parse_address(" сервер.рф:7 ").unwrap(),
			("сервер.рф".into(), 7)
		);
		assert_eq!(parse_address("[::1]:9").unwrap(), ("::1".into(), 9));
		for bad in [
			"", ":1", "a b", "a:0", "a:99999", "--demo", "[x]:1", "a/b", "[::1]x",
		] {
			assert!(parse_address(bad).is_err(), "{bad}");
		}
	}

	#[test]
	fn emoji_is_written_the_way_java_reads_it() {
		assert_eq!(
			text("😀").unwrap(),
			[0, 6, 0xed, 0xa0, 0xbd, 0xed, 0xb8, 0x80]
		);
	}

	#[tokio::test]
	async fn reads_the_status_of_a_real_socket() {
		let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
		let port = listener.local_addr().unwrap().port();
		tokio::spawn(async move {
			let (mut stream, _) = listener.accept().await.unwrap();
			let mut request = [0; 64];
			let _ = stream.read(&mut request).await.unwrap();
			let json = r#"{"version":{"name":"§aPaper 1.21"},"players":{"online":3,"max":20},"description":{"text":"§6При","extra":[{"text":"вет"},"\n мир"]}}"#;
			let mut body = vec![0];
			write_varint(&mut body, json.len() as i32);
			body.extend(json.as_bytes());
			let mut packet = Vec::new();
			write_varint(&mut packet, body.len() as i32);
			packet.extend(body);
			stream.write_all(&packet).await.unwrap();
		});
		let status = ping_server(&format!("127.0.0.1:{port}")).await.unwrap();
		assert_eq!((status.online, status.max), (Some(3), Some(20)));
		assert_eq!(status.motd, "Привет мир");
		assert_eq!(status.version.as_deref(), Some("Paper 1.21"));
	}
}
