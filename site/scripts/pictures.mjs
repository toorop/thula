// Makes public/og.png from scripts/og.html, and the other icons from public/favicon.svg.
// Run it by hand after a change, with `npm run pictures`. It needs Chromium.
import { execFileSync } from 'node:child_process';
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const shot = join(tmpdir(), `thula-og-${process.pid}.png`);
execFileSync(process.env.CHROMIUM ?? 'chromium', ['--headless=new', '--allow-file-access-from-files', '--hide-scrollbars', '--force-device-scale-factor=1', '--window-size=1200,630', '--virtual-time-budget=2000', `--screenshot=${shot}`, `file://${at('og.html')}`], { stdio: 'ignore' });
await sharp(shot).png({ palette: true, colours: 64 }).toFile(at('../public/og.png'));
rmSync(shot);

const svg = readFileSync(at('../public/favicon.svg'));
const png = (size) => sharp(svg, { density: 600 }).resize(size, size).png().toBuffer();
writeFileSync(at('../public/apple-touch-icon.png'), await png(180));

// An .ico file: 6 bytes, then 16 for each picture, then the pictures.
const sizes = [16, 32, 48];
const pictures = await Promise.all(sizes.map(png));
const head = Buffer.alloc(6 + 16 * sizes.length);
head.writeUInt16LE(1, 2);
head.writeUInt16LE(sizes.length, 4);
let offset = head.length;
sizes.forEach((size, i) => {
	const entry = 6 + 16 * i;
	head.writeUInt8(size, entry);
	head.writeUInt8(size, entry + 1);
	head.writeUInt16LE(1, entry + 4);
	head.writeUInt16LE(32, entry + 6);
	head.writeUInt32LE(pictures[i].length, entry + 8);
	head.writeUInt32LE(offset, entry + 12);
	offset += pictures[i].length;
});
writeFileSync(at('../public/favicon.ico'), Buffer.concat([head, ...pictures]));
