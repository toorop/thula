// `false` closes the site to the search engines: "noindex" on every page, and /robots.txt.
export const PUBLIC = true;
export const SITE = 'https://thula.dppst.com';
export const REPO = 'https://github.com/toorop/thula';
export const KOFI = 'https://ko-fi.com/dppst';
/** By card, for who does not know Ko-fi. */
export const STRIPE = 'https://donate.stripe.com/9B69ATe2p5kp2ye7CL9ws00';

/** Umami, on a server of Stéphane: visits are counted without cookies. Only the real address is counted. */
const UMAMI = '082861c4-cebd-48fc-bcad-1b3fff3977f9';

/** The name of a click on a link that leaves the site, in Umami. Runs in the browser. */
export function clickName(href, host) {
	const url = new URL(href);
	if (url.host === host && url.searchParams.has('get')) return 'download';
	if (!/^https?:$/.test(url.protocol) || (url.host === host && !/\.(exe|dmg|zip|gz|AppImage)$/.test(url.pathname))) return;
	if (url.host === host || /^\/toorop\/thula\/releases\/./.test(url.pathname)) return 'download';
	return { 'ko-fi.com': 'ko-fi', 'donate.stripe.com': 'stripe', 'github.com': 'github' }[url.host] ?? 'link';
}
// Umami reads these attributes at the click. `from`: which page, and which part of it.
const NAME_CLICKS = `addEventListener('DOMContentLoaded', () => {
	const clickName = ${clickName};
	for (const a of document.querySelectorAll('a[href]')) {
		const name = clickName(a.href, location.host);
		if (!name) continue;
		a.dataset.umamiEvent = name;
		a.dataset.umamiEventUrl = a.href;
		a.dataset.umamiEventFrom = a.closest('header') ? 'header' : a.closest('footer') ? 'footer' : 'page';
	}
});`;

/** In the head of every page, for Base.astro and for Starlight. */
export const HEAD = [
	...(PUBLIC ? [] : [{ tag: 'meta', attrs: { name: 'robots', content: 'noindex' } }]),
	{ tag: 'script', attrs: { defer: true, src: 'https://umami.dppst.com/script.js', 'data-website-id': UMAMI, 'data-domains': 'thula.dppst.com' } },
	{ tag: 'script', content: NAME_CLICKS },
	// Proves to Google Search Console that the site is ours. It has to stay.
	{ tag: 'meta', attrs: { name: 'google-site-verification', content: 'YcZyLaXA2hYQaxrC9DJUllHu-XHsle82JsczaKiRuCs' } },
	{ tag: 'link', attrs: { rel: 'icon', href: '/favicon.ico', sizes: '32x32' } },
	{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/apple-touch-icon.png' } },
	{ tag: 'meta', attrs: { name: 'theme-color', content: '#a9e6bd' } },
	{ tag: 'meta', attrs: { property: 'og:image', content: `${SITE}/og.png` } },
	{ tag: 'meta', attrs: { property: 'og:image:width', content: '1200' } },
	{ tag: 'meta', attrs: { property: 'og:image:height', content: '630' } },
	{ tag: 'meta', attrs: { property: 'og:image:alt', content: 'Thula: you talk, it types. Free and open source voice dictation.' } },
	{ tag: 'meta', attrs: { name: 'twitter:card', content: 'summary_large_image' } },
];
