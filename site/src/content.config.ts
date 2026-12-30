import { defineCollection } from 'astro:content';
import { z } from 'astro/zod';
import { docsLoader } from '@astrojs/starlight/loaders';
import { docsSchema } from '@astrojs/starlight/schema';

export const collections = {
	docs: defineCollection({
		loader: docsLoader(),
		// `ask`: what the reader wants help with, for the prompt under the title (PageTitle.astro).
		// `searchTitle`: a title that says more, for the search engines (Head.astro).
		schema: docsSchema({ extend: z.object({ ask: z.string().optional(), searchTitle: z.string().optional() }) }),
	}),
};
