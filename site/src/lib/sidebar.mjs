// The pages of the documentation, in their order: for the menu, and for what the AI assistants read.
const group = (label, ...items) => ({ label, collapsed: true, items });
const first = (slug, label = 'Overview') => ({ label, slug });

export const sidebar = [
	{
		label: 'Getting started',
		items: [
			first('docs', 'What Thula is'),
			group('Install', 'docs/install-ubuntu', 'docs/install-arch', 'docs/install-linux', 'docs/install-windows', 'docs/install-mac'),
			'docs/first-dictation',
			'docs/window',
			'docs/ai-assistant',
		],
	},
	{
		label: 'Engines',
		items: [
			first('docs/engines', 'Choose an engine'),
			group('On your computer', 'docs/engines/local', first('docs/engines/by-language', 'Models by language'), 'docs/engines/your-computer'),
			'docs/engines/openrouter',
			'docs/engines/gemini',
			group(
				'Another service',
				first('docs/engines/another-service', 'Add a service'),
				'docs/engines/groq',
				'docs/engines/openai',
				'docs/engines/own-server',
				'docs/engines/service-errors',
				'docs/engines/service-format',
			),
		],
	},
	{
		label: 'Every day',
		items: [
			'docs/dictating',
			first('docs/claude-code', 'Claude Code and Codex'),
			group('Dictation keys', first('docs/dictation-keys', 'Choose your keys'), 'docs/dictation-keys/windows', 'docs/dictation-keys/mac', 'docs/dictation-keys/omarchy', 'docs/dictation-keys/gnome'),
			'docs/profiles',
			'docs/language-and-style',
			group('Vocabulary', first('docs/vocabulary', 'Your words'), 'docs/vocabulary/file'),
			'docs/last-texts',
			'docs/pasting',
		],
	},
	{ label: 'Settings and files', items: ['docs/app-settings', 'docs/updates', 'docs/command-line', 'docs/settings-file', 'docs/files'] },
	{
		label: 'Help',
		items: [
			group(
				'Troubleshooting',
				first('docs/troubleshooting', 'Find your case'),
				'docs/troubleshooting/keys-and-microphone',
				'docs/troubleshooting/the-text',
				'docs/troubleshooting/messages',
				'docs/troubleshooting/window-and-icon',
			),
			'docs/get-help',
			'docs/privacy',
		],
	},
	{ label: 'About Thula', items: ['docs/why-thula', 'docs/compare', 'docs/changelog', 'docs/credits'] },
];

const slugs = (items) => items.flatMap((item) => (typeof item === 'string' ? item : (item.slug ?? slugs(item.items))));
export const order = slugs(sidebar);
