// @ts-check
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';
import starlight from '@astrojs/starlight';
import { HEAD, SITE } from './src/lib/launch.mjs';
import { modified } from './src/lib/modified.mjs';
import { sidebar } from './src/lib/sidebar.mjs';

// The home page is in src/pages, the documentation under /docs/ has Starlight.
// The site stays private until its launch: src/lib/launch.mjs says so.
export default defineConfig({
	site: SITE,
	trailingSlash: 'always',
	devToolbar: { enabled: false },
	integrations: [
		// Takes the place of the one of Starlight, to say when each page changed.
		sitemap({ serialize: (item) => ({ ...item, lastmod: modified(new URL(item.url).pathname) }) }),
		starlight({
			title: 'Thula',
			description: 'Voice dictation with the engine of your choice: you speak, and the text is written where you type.',
			logo: { src: './src/assets/logo.svg' },
			favicon: '/favicon.svg',
			head: HEAD,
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
