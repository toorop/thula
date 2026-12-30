// The pages of the documentation, in their order: for the menu, and for what the AI assistants read.
export const sidebar = [
	{
		label: 'Getting started',
		items: [{ label: 'What Thula is', slug: 'docs' }, 'docs/install-linux', 'docs/install-windows', 'docs/install-mac', 'docs/first-dictation', 'docs/window', 'docs/ai-assistant'],
	},
	{
		label: 'Engines',
		items: [
			{ label: 'Choose an engine', slug: 'docs/engines' },
			'docs/engines/local',
			'docs/engines/openrouter',
			'docs/engines/gemini',
			'docs/engines/another-service',
		],
	},
	{
		label: 'Every day',
		items: ['docs/dictating', 'docs/dictation-keys', 'docs/profiles', 'docs/language-and-style', 'docs/vocabulary', 'docs/last-texts', 'docs/pasting'],
	},
	{
		label: 'Settings and files',
		items: ['docs/app-settings', 'docs/command-line', 'docs/settings-file', 'docs/files'],
	},
	{ label: 'Help', items: ['docs/privacy', 'docs/troubleshooting', 'docs/credits'] },
];
