// What the pages are about, for the search engines (schema.org).
import { REPO, SITE } from './launch.mjs';

export const AUTHOR = {
	'@type': 'Person',
	'@id': `${SITE}/#author`,
	name: 'Stéphane Depierrepont',
	url: 'https://dppst.com/',
	sameAs: ['https://github.com/toorop'],
};
export const website = (description: string) => ({
	'@context': 'https://schema.org',
	'@type': 'WebSite',
	'@id': `${SITE}/#website`,
	name: 'Thula',
	url: `${SITE}/`,
	description,
	inLanguage: 'en',
	publisher: AUTHOR,
});
export const software = (description: string) => ({
	'@context': 'https://schema.org',
	'@type': 'SoftwareApplication',
	'@id': `${SITE}/#software`,
	name: 'Thula',
	url: `${SITE}/`,
	image: `${SITE}/og.png`,
	description,
	applicationCategory: 'UtilitiesApplication',
	applicationSubCategory: 'Voice dictation',
	operatingSystem: 'Linux, Windows, macOS',
	isAccessibleForFree: true,
	license: 'https://www.gnu.org/licenses/gpl-3.0.html',
	offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
	softwareHelp: { '@type': 'CreativeWork', url: `${SITE}/docs/` },
	sameAs: [REPO],
	author: AUTHOR,
});
export const breadcrumbs = (...pages: [name: string, path: string][]) => ({
	'@context': 'https://schema.org',
	'@type': 'BreadcrumbList',
	itemListElement: [['Thula', '/'], ...pages].map(([name, path], i) => ({ '@type': 'ListItem', position: i + 1, name, item: SITE + path })),
});
export const article = (headline: string, description: string | undefined, path: string, dateModified?: string) => ({
	'@context': 'https://schema.org',
	'@type': 'TechArticle',
	headline,
	description,
	url: SITE + path,
	image: `${SITE}/og.png`,
	dateModified,
	inLanguage: 'en',
	author: AUTHOR,
	publisher: { '@id': AUTHOR['@id'] },
	about: { '@id': `${SITE}/#software` },
	isPartOf: { '@id': `${SITE}/#website` },
});
