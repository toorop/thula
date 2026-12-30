// Nothing is public yet. On the day of the launch, `true` lets the search engines in:
// the pages lose their "noindex", and /robots.txt opens.
export const PUBLIC = false;
export const SITE = 'https://thula.dppst.com';
export const REPO = 'https://github.com/toorop/thula';
export const KOFI = 'https://ko-fi.com/dppst';

/** Umami, on a server of Stéphane: visits are counted without cookies. Without a number, nothing is counted. */
const UMAMI = '';

/** In the head of every page, for Base.astro and for Starlight. */
export const HEAD = [
	...(PUBLIC ? [] : [{ tag: 'meta', attrs: { name: 'robots', content: 'noindex' } }]),
	...(UMAMI ? [{ tag: 'script', attrs: { defer: true, src: 'https://umami.dppst.com/script.js', 'data-website-id': UMAMI, 'data-domains': 'thula.dppst.com' } }] : []),
	{ tag: 'link', attrs: { rel: 'icon', href: '/favicon.ico', sizes: '32x32' } },
	{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/apple-touch-icon.png' } },
	{ tag: 'meta', attrs: { name: 'theme-color', content: '#a9e6bd' } },
	{ tag: 'meta', attrs: { property: 'og:image', content: `${SITE}/og.png` } },
	{ tag: 'meta', attrs: { property: 'og:image:width', content: '1200' } },
	{ tag: 'meta', attrs: { property: 'og:image:height', content: '630' } },
	{ tag: 'meta', attrs: { property: 'og:image:alt', content: 'Thula: you talk, it types. Free and open source voice dictation.' } },
	{ tag: 'meta', attrs: { name: 'twitter:card', content: 'summary_large_image' } },
];
