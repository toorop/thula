// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { PUBLIC } from './src/lib/launch.mjs';
import { sidebar } from './src/lib/sidebar.mjs';

// The home page is in src/pages, the documentation under /docs/ has Starlight.
// The site stays private until its launch: robots.txt and src/lib/launch.mjs say so.
export default defineConfig({
	site: 'https://thula.dppst.com',
	trailingSlash: 'always',
	devToolbar: { enabled: false },
	integrations: [
		starlight({
			title: 'Thula',
			description: 'Voice dictation with the engine of your choice: you speak, and the text is written where you type.',
			logo: { src: './src/assets/logo.svg' },
			favicon: '/favicon.svg',
			head: PUBLIC ? [] : [{ tag: 'meta', attrs: { name: 'robots', content: 'noindex' } }],
			customCss: ['@fontsource-variable/archivo/wdth.css', './src/styles/docs.css'],
			components: {
				// One look, a light one, like the application.
				ThemeProvider: './src/components/starlight/ThemeProvider.astro',
				ThemeSelect: './src/components/starlight/ThemeSelect.astro',
				SocialIcons: './src/components/Links.astro',
				PageTitle: './src/components/starlight/PageTitle.astro',
				Head: './src/components/starlight/Head.astro',
			},
			sidebar,
		}),
	],
});
