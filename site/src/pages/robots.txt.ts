// Closed until the launch. Then every search engine and AI assistant is welcome: Thula is free, and
// an assistant that knows it can help the people who use it.
import type { APIRoute } from 'astro';
import { PUBLIC, SITE } from '../lib/launch.mjs';

export const GET: APIRoute = () =>
	new Response(
		PUBLIC
			? `User-agent: *\nContent-Signal: search=yes, ai-input=yes, ai-train=yes\nAllow: /\n\nSitemap: ${SITE}/sitemap-index.xml\n`
			: 'User-agent: *\nDisallow: /\n',
	);
