// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// Only the documentation for now, under /docs/: the home page will take the root later.
// The site stays private until Thula is released: robots.txt and the tag below say so.
export default defineConfig({
	site: 'https://thula.dppst.com',
	trailingSlash: 'always',
	redirects: { '/': '/docs/' },
	integrations: [
		starlight({
			title: 'Thula',
			description: 'Voice dictation with the engine of your choice: you speak, and the text is written where you type.',
			logo: { src: './src/assets/logo.svg' },
			favicon: '/favicon.svg',
			head: [{ tag: 'meta', attrs: { name: 'robots', content: 'noindex' } }],
			customCss: ['@fontsource-variable/archivo/wdth.css', './src/styles/docs.css'],
			components: {
				// One look, a light one, like the application.
				ThemeProvider: './src/components/starlight/ThemeProvider.astro',
				ThemeSelect: './src/components/starlight/ThemeSelect.astro',
			},
			sidebar: [
				{
					label: 'Getting started',
					items: [{ label: 'What Thula is', slug: 'docs' }, 'docs/install-windows', 'docs/install-mac', 'docs/first-dictation', 'docs/window'],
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
			],
		}),
	],
});
