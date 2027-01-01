import { invoke as nativeInvoke } from './ipc-diagnostics.ts'
import { reportJavaError } from './java-runtime.ts'
async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
	try {
		return await nativeInvoke<T>(command, args)
	} catch (error) {
		reportJavaError(error)
		throw error
	}
}

export type Loader = 'vanilla' | 'fabric' | 'forge' | 'neoforge' | 'quilt'
export const loaderNames: Record<Loader, string> = {
	vanilla: 'Vanilla',
	fabric: 'Fabric',
	forge: 'Forge',
	neoforge: 'NeoForge',
	quilt: 'Quilt',
}
export type Instance = {
	id: string
	name: string
	game_version: string
	loader: Loader
	loader_version: string | null
	kind: string
	edition: string | null
	manifest_version: string | null
	status: string
	memory_mb: number
	window_width: number | null
	window_height: number | null
	fullscreen: boolean | null
	java_path: string | null
	directory: string
	icon?: string | null
	mod_count?: number
	last_played?: number | null
	jvm_args?: string
	/** Observed play time of every account. */
	played_ms?: number
} & Partial<InstanceDetails>
/** How the player organises the library; it can change even while the game runs. */
export type InstanceDetails = { favorite: boolean; group: string | null; notes: string }
/** Where the game goes right after the start. */
export type LaunchTarget = { world: string } | { server: string }
export type CreateInstance = {
	name: string
	game_version: string
	loader: Loader
	loader_version: string | null
	memory_mb: number
	window_width?: number | null
	window_height?: number | null
	fullscreen?: boolean | null
	java_path: string | null
	jvm_args?: string
}
export type InstalledContent = {
	id: string
	instance_id: string
	project_id: string | null
	version_id: string | null
	version_number?: string | null
	name: string
	kind: string
	path: string
	sha512: string
	enabled: boolean
	managed: boolean
	source_url: string | null
}
export type ContentKind = 'mod' | 'modpack' | 'resourcepack' | 'shader'
export const contentKindNames: Record<string, string> = {
	mod: 'Мод',
	modpack: 'Модпак',
	resourcepack: 'Набор ресурсов',
	shader: 'Шейдер',
}
export type SearchRequest = {
	query: string
	kind: ContentKind
	/** Any of these. */
	game_versions: string[]
	loaders: string[]
	/** All of these. */
	categories: string[]
	excluded_categories: string[]
	excluded_projects: string[]
	environments: string[]
	open_source: boolean
	sort: string
	channel: 'stable' | 'beta'
	offset: number
	limit: number
}
export type SideSupport = 'required' | 'optional' | 'unsupported' | 'unknown'
export type SearchHit = {
	project_id: string
	slug: string
	title: string
	description: string
	author: string
	icon_url: string | null
	downloads: number
	follows?: number
	categories: string[]
	display_categories?: string[]
	versions: string[]
	date_created?: string
	date_modified: string
	project_type: string
	client_side?: SideSupport
	server_side?: SideSupport
}
export type CategoryTag = { name: string; header: string }
export type SearchResult = { hits: SearchHit[]; offset: number; total_hits: number }
export type Project = {
	id: string
	slug: string
	title: string
	description: string
	body: string
	project_type: string
	icon_url: string | null
	downloads: number
	categories: string[]
	game_versions: string[]
	loaders: string[]
	updated: string
	team?: string
}
export type ProjectVersion = {
	id: string
	project_id: string
	name: string
	version_number: string
	version_type: 'release' | 'beta' | 'alpha'
	game_versions: string[]
	loaders: string[]
	date_published: string
	downloads: number
	files: { filename: string; size: number; primary: boolean; url: string }[]
	dependencies: { project_id: string | null; version_id: string | null; dependency_type: string }[]
}
export type GameVersion = { id: string; type: string; release_time?: string }
export type LoaderVersion = { id: string; stable: boolean }
export type ContentUpdate = {
	content_id: string
	current_version: string
	next_version: string
	name: string
}
export type Progress = {
	id: string
	instance_id: string | null
	operation: string
	phase: string
	completed: number
	total: number
	bytes_per_second?: number
	message: string
	cancellable: boolean
	error: string | null
}
export type RunningGame = { instance_id: string; pid: number; started_at: number; log_path: string }

export type EditionManifest = {
	schemaVersion: number
	id: string
	version: string
	minecraft: string
	loader: { kind: Loader; version: string | null }
	files: {
		path: string
		url: string
		sha256: string
		size: number
		required: boolean
		updatePolicy: 'managed_only' | 'preserve'
	}[]
	java: { major: number }
	memory: { minimumMb: number; recommendedMb: number; maximumMb: number }
	launch: { jvmArgs: string[]; gameArgs: string[] }
	servers: { name: string; address: string }[]
	releaseChannel: string
	changelog: string
}
export type EditionAvailability = {
	id: string
	channel: string
	available: boolean
	manifest: EditionManifest | null
	error: string | null
}
export type UpdatePlan = {
	instance_id: string
	from_version: string | null
	to_version: string
	added: string[]
	changed: string[]
	removed: string[]
	conflicts: string[]
	changelog: string
	download_bytes: number
}

export type World = {
	folder: string
	name: string
	last_played: number | null
	size_bytes: number | null
	icon: string | null
	mode: 'survival' | 'creative' | 'adventure' | 'spectator' | null
	hardcore: boolean
	version: string | null
}
export type WorldBackup = { file: string; world: string; created_at: number; size_bytes: number }
export type Server = { index: number; name: string; address: string; icon: string | null }
export type ServerStatus = {
	online: number | null
	max: number | null
	motd: string
	version: string | null
	latency_ms: number
}
export type StorageUsage = {
	instances: number
	minecraft: number
	java: number
	backups: number
	history: number
	trash: number
	logs: number
}
export type ProjectSummary = { id: string; slug: string; title: string; icon_url: string | null }
export type JavaRuntime = { path: string; major: number; architecture: string }
export const gameApi = {
	javaRuntimes: () => invoke<JavaRuntime[]>('core_java_runtimes'),
	detectInstanceJava: (instanceId: string) =>
		invoke<JavaRuntime | null>('core_detect_instance_java', { instanceId }),
	pickJava: (instanceId: string | null = null) =>
		invoke<JavaRuntime | null>('core_pick_java', { instanceId }),
	selectJava: (instanceId: string, path: string) =>
		invoke<JavaRuntime>('core_select_java', { instanceId, path }),
	javaDownload: (major: number) => invoke<JavaRuntime>('core_java_download', { major }),
	gameLogTail: (instanceId: string) => invoke<string>('core_game_log_tail', { instanceId }),
	editions: (channel: 'stable' | 'beta') =>
		invoke<EditionAvailability[]>('core_editions', { channel }),
	installEdition: (editionId: string, channel: 'stable' | 'beta') =>
		invoke<string>('core_install_edition', { editionId, channel }),
	checkEditionUpdate: (instanceId: string, channel: 'stable' | 'beta') =>
		invoke<UpdatePlan>('core_check_edition_update', { instanceId, channel }),
	applyEditionUpdate: (instanceId: string, channel: 'stable' | 'beta') =>
		invoke<string>('core_apply_edition_update', { instanceId, channel }),
	resumeEditionInstall: (instanceId: string, channel: 'stable' | 'beta') =>
		invoke<string>('core_resume_edition_install', { instanceId, channel }),
	rollbackAvailable: (instanceId: string) =>
		invoke<boolean>('core_rollback_available', { instanceId }),
	instances: () => invoke<Instance[]>('core_instances'),
	create: (request: CreateInstance) => invoke<Instance>('core_create_instance', { request }),
	edit: (instanceId: string, request: CreateInstance) =>
		invoke<Instance>('core_edit_instance', { instanceId, request }),
	remove: (instanceId: string) => invoke<void>('core_delete_instance', { instanceId }),
	duplicate: (instanceId: string, name: string) =>
		invoke<Instance>('core_duplicate_instance', { instanceId, name }),
	content: (instanceId: string) => invoke<InstalledContent[]>('core_content', { instanceId }),
	worlds: (instanceId: string) => invoke<World[]>('core_worlds', { instanceId }),
	openWorld: (instanceId: string, folder: string) =>
		invoke<void>('core_open_world', { instanceId, folder }),
	projectSummaries: (projectIds: string[]) =>
		invoke<ProjectSummary[]>('core_project_summaries', { projectIds }),
	toggleContent: (contentId: string, enabled: boolean) =>
		invoke<void>('core_toggle_content', { contentId, enabled }),
	removeContent: (contentId: string) => invoke<void>('core_remove_content', { contentId }),
	checkUpdates: (instanceId: string) =>
		invoke<ContentUpdate[]>('core_check_updates', { instanceId }),
	updateContent: (instanceId: string, contentIds: string[]) =>
		invoke<string>('core_update_content', { instanceId, contentIds }),
	rollback: (instanceId: string) => invoke<void>('core_rollback', { instanceId }),
	search: (request: SearchRequest) => invoke<SearchResult>('core_search', { request }),
	project: (projectId: string) => invoke<Project>('core_project', { projectId }),
	versions: (projectId: string, gameVersion: string | null = null, loader: string | null = null) =>
		invoke<ProjectVersion[]>('core_versions', { projectId, gameVersion, loader }),
	installContent: (instanceId: string, projectId: string, versionId: string, kind: ContentKind) =>
		invoke<string>('core_install_content', {
			request: { instance_id: instanceId, project_id: projectId, version_id: versionId, kind },
		}),
	installModpack: (projectId: string, versionId: string, name: string) =>
		invoke<string>('core_install_modpack', { projectId, versionId, name }),
	installGame: (instanceId: string) => invoke<string>('core_install_game', { instanceId }),
	launch: (instanceId: string, target: LaunchTarget | null = null) =>
		invoke<RunningGame>('core_launch', { instanceId, target }),
	setDetails: (instanceId: string, details: InstanceDetails) =>
		invoke<Instance>('core_set_instance_details', { instanceId, details }),
	servers: (instanceId: string) => invoke<Server[]>('core_servers', { instanceId }),
	addServer: (instanceId: string, name: string, address: string) =>
		invoke<Server[]>('core_add_server', { instanceId, name, address }),
	removeServer: (instanceId: string, server: Server) =>
		invoke<Server[]>('core_remove_server', {
			instanceId,
			index: server.index,
			address: server.address,
		}),
	pingServer: (address: string) => invoke<ServerStatus>('core_ping_server', { address }),
	worldBackups: (instanceId: string) => invoke<WorldBackup[]>('core_world_backups', { instanceId }),
	backupWorld: (instanceId: string, folder: string) =>
		invoke<WorldBackup[]>('core_backup_world', { instanceId, folder }),
	restoreWorld: (instanceId: string, file: string) =>
		invoke<string>('core_restore_world', { instanceId, file }),
	deleteWorld: (instanceId: string, folder: string) =>
		invoke<void>('core_delete_world', { instanceId, folder }),
	deleteWorldBackup: (instanceId: string, file: string) =>
		invoke<WorldBackup[]>('core_delete_world_backup', { instanceId, file }),
	pickContentFiles: () => invoke<string[]>('pick_content_files'),
	addFiles: (instanceId: string, paths: string[]) =>
		invoke<string>('core_add_files', { instanceId, paths }),
	findUntrackedContent: (instanceId: string) =>
		invoke<number>('core_find_untracked_content', { instanceId }),
	shareLog: (instanceId: string) => invoke<string>('core_share_log', { instanceId }),
	storageUsage: () => invoke<StorageUsage>('core_storage_usage'),
	emptyTrash: () => invoke<void>('core_empty_trash'),
	clearLogs: () => invoke<void>('core_clear_logs'),
	createShortcut: (instanceId: string) => invoke<string>('core_create_shortcut', { instanceId }),
	stop: (instanceId: string) => invoke<void>('core_stop', { instanceId }),
	jobs: () => invoke<Progress[]>('core_jobs'),
	cancel: (jobId: string) => invoke<void>('core_cancel', { jobId }),
	gameVersions: () => invoke<GameVersion[]>('core_game_versions'),
	loaderVersions: (loader: Loader, gameVersion: string) =>
		invoke<LoaderVersion[]>('core_loader_versions', { loader, gameVersion }),
	categories: (kind: ContentKind) => invoke<CategoryTag[]>('core_categories', { kind }),
	openFolder: (instanceId: string) => invoke<void>('core_open_folder', { instanceId }),
	openBackupFolder: () => invoke<void>('core_open_backup_folder'),
	pickIcon: (instanceId: string) => invoke<Instance | null>('pick_instance_icon', { instanceId }),
	pickImport: () => invoke<string | null>('pick_import_pack'),
	importPack: (path: string, name: string) => invoke<Instance>('core_import_pack', { path, name }),
	pickExport: (instanceId: string) => invoke<string | null>('pick_export_pack', { instanceId }),
	exportPack: (instanceId: string, path: string) =>
		invoke<void>('core_export_pack', { instanceId, path }),
}

export function compatibleVersions(
	versions: ProjectVersion[],
	instance: Instance | undefined,
	kind: string = 'mod',
): ProjectVersion[] {
	if (!instance) return []
	return versions.filter(
		(version) =>
			version.game_versions.includes(instance.game_version) &&
			(kind !== 'mod' || version.loaders.includes(instance.loader)),
	)
}
export function statusLabel(status: string): string {
	return (
		(
			{
				created: 'Нужна установка',
				ready: 'Готов к игре',
				running: 'Игра запущена',
				installing: 'Устанавливаем…',
				error: 'Нужна проверка',
			} as Record<string, string>
		)[status] || 'Локальная сборка'
	)
}
export function displayError(reason: unknown): string {
	const java = reportJavaError(reason)
	if (java) return java.message
	return typeof reason === 'string'
		? reason
		: reason instanceof Error
			? reason.message
			: 'Не удалось выполнить действие. Попробуйте ещё раз.'
}

export function operationError(reason: string): string {
	const java = reportJavaError(reason)
	if (java) return java.message
	if (/network request failed|request timed out|error sending request/i.test(reason))
		return 'Не удалось загрузить файлы. Проверьте подключение к сети и повторите действие.'
	if (/^(operation )?cancelled$/i.test(reason)) return 'Операция отменена.'
	return reason
}
