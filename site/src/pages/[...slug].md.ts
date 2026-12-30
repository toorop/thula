import type { APIRoute } from 'astro';
import { markdownUrl, pageMarkdown, pages } from '../lib/markdown';

export const getStaticPaths = async () =>
	(await pages()).map((page) => ({ params: { slug: markdownUrl(page.id).slice(1, -3) }, props: { page } }));

export const GET: APIRoute = ({ props }) =>
	new Response(pageMarkdown(props.page), { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } });
