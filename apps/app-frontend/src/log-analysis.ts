/** Known messages of the game log and what a player can do about them. */
export type LogHint = { id: string; title: string; advice: string }
const rules: (LogHint & { pattern: RegExp })[] = [
	{
		id: 'memory',
		pattern: /java\.lang\.OutOfMemoryError|There is insufficient memory for the Java Runtime/,
		title: 'Игре не хватило памяти',
		advice:
			'Увеличьте память в настройках сборки, раздел «Переопределения», или уберите тяжёлые моды.',
	},
	{
		id: 'java',
		pattern: /UnsupportedClassVersionError|has been compiled by a more recent version of the Java/,
		title: 'Моду нужна более новая Java',
		advice:
			'Выключите переопределение Java у сборки, чтобы лаунчер сам выбрал версию, или проверьте мод.',
	},
	{
		id: 'dependency',
		pattern:
			/Incompatible mods found|Mod resolution (?:encountered|failed)|requires (?:any )?version .+ (?:of|or later)|Missing or unsupported mandatory dependencies|Missing mandatory dependencies/i,
		title: 'Моды не подходят друг другу или не хватает зависимости',
		advice:
			'Найдите в журнале строку с названием мода, затем установите или обновите его в каталоге.',
	},
	{
		id: 'duplicate',
		pattern: /DuplicateModsFoundException|Found duplicate mods|Duplicate mod(?:s| ID)/i,
		title: 'Один мод установлен дважды',
		advice: 'Оставьте в списке контента одну версию мода и удалите лишнюю.',
	},
	{
		id: 'mixin',
		pattern: /MixinApplyError|InvalidMixinException|MixinTransformerError|Mixin apply .*failed/,
		title: 'Мод не смог изменить код игры',
		advice:
			'Чаще всего мод сделан для другой версии. Обновите мод из строки ошибки или временно выключите его.',
	},
	{
		id: 'graphics',
		pattern:
			/Pixel format not accelerated|GLFW error 6554[23]|WGL: The driver does not appear to support OpenGL|Failed to create (?:the )?(?:GLFW )?window/i,
		title: 'Видеокарта не создала окно игры',
		advice: 'Обновите драйвер видеокарты с сайта её производителя и перезагрузите компьютер.',
	},
	{
		id: 'driver',
		pattern: /EXCEPTION_ACCESS_VIOLATION|# A fatal error has been detected by the Java Runtime/,
		title: 'Сбой в драйвере или в самой Java',
		advice:
			'Обновите драйвер видеокарты. Если сбой остался, выключите шейдеры и моды на графику по одному.',
	},
	{
		id: 'session',
		pattern: /Invalid session|Failed to verify username|InvalidCredentialsException/i,
		title: 'Сервер не принял сеанс аккаунта',
		advice: 'Обновите данные профиля на странице «Аккаунты» и запустите игру снова.',
	},
	{
		id: 'world',
		pattern: /session\.lock: already locked|Failed to lock world|DirectoryLock\$LockException/i,
		title: 'Мир уже открыт другой игрой',
		advice: 'Закройте второй Minecraft с этим миром. Если его нет, завершите процесс Java.',
	},
	{
		id: 'disk',
		pattern:
			/No space left on device|There is not enough space on the disk|Недостаточно места на диске/i,
		title: 'На диске закончилось место',
		advice: 'Освободите место, например в настройках лаунчера, раздел «Управление ресурсами».',
	},
]
export function analyzeLog(lines: readonly string[]): LogHint[] {
	const text = lines.join('\n')
	return rules
		.filter((rule) => rule.pattern.test(text))
		.map(({ id, title, advice }) => ({ id, title, advice }))
}
