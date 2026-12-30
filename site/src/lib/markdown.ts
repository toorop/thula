// Each page of the documentation also exists as Markdown, for the AI assistants:
// /docs/privacy/ -> /docs/privacy.md. /llms.txt lists them, /llms-full.txt holds them all.
import { getCollection } from 'astro:content';
import { SITE } from './launch.mjs';
import { sidebar } from './sidebar.mjs';

const slug = (id: string) => id.replace(/\/index$/, '');
export const markdownUrl = (id: string) => `/${slug(id)}.md`;

interface Page { id: string; data: { title: string; description?: string }; body?: string }
export function pageMarkdown({ id, data, body = '' }: Page): string {
	const text = body.replace(/\]\(\//g, `](${SITE}/`).trim();
	return `# ${data.title}\n\nURL: ${SITE}/${slug(id)}/\n\n> ${data.description}\n\n${text}\n`;
}

/** The pages in the order of the menu. One that is not in the menu stops the build. */
export async function pages() {
	const order = sidebar.flatMap(({ items }) => items.map((item) => (typeof item === 'string' ? item : item.slug)));
	const all = (await getCollection('docs')).filter(({ id }) => id !== '404');
	for (const { id } of all) if (!order.includes(slug(id))) throw new Error(`${id} is not in src/lib/sidebar.mjs`);
	return all.sort((a, b) => order.indexOf(slug(a.id)) - order.indexOf(slug(b.id)));
}
