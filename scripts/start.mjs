// Builds and starts the app for everyday use: `npm start`. Works on macOS, Windows and Linux.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, rmSync } from 'node:fs';
import { createServer } from 'node:net';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const isWindows = process.platform === 'win32';
const binary = join(root, 'target', 'release', isWindows ? 'hallatlan.exe' : 'hallatlan');
const port = process.env.SERVER_PORT ?? '8000';
const url = `http://127.0.0.1:${port}`;

// Variables set here win over the ones in .env.
const env = {
    ...process.env,
    APP_ENV: 'production',
    APP_DEBUG: 'false',
    APP_URL: url,
    SERVER_HOST: '127.0.0.1',
    SERVER_PORT: port,
};

function fail(message) {
    console.error(`\n${message}`);
    process.exit(1);
}

function run(title, command, args, options = {}) {
    console.log(`\n${title}`);
    const { status } = spawnSync(command, args, { cwd: root, stdio: 'inherit', ...options });

    if (status !== 0) {
        fail('Ez a lépés nem sikerült, az alkalmazás nem indult el. A hiba oka fentebb olvasható.');
    }
}

const isPortFree = () =>
    new Promise((resolve) => {
        const probe = createServer();
        probe.once('error', () => resolve(false));
        probe.listen(Number(port), '127.0.0.1', () => probe.close(() => resolve(true)));
    });

function openBrowser() {
    if (process.env.BROWSER === 'none') {
        return;
    }

    const [command, args] = isWindows
        ? ['cmd', ['/c', 'start', '', url]]
        : [process.platform === 'darwin' ? 'open' : 'xdg-open', [url]];

    spawn(command, args, { stdio: 'ignore', detached: true })
        .on('error', () => {})
        .unref();
}

async function isUp() {
    try {
        return (await fetch(`${url}/up`)).ok;
    } catch {
        return false;
    }
}

if (!(await isPortFree())) {
    fail(`A(z) ${port}. port foglalt. Lehet, hogy az alkalmazás már fut, nézd meg itt: ${url}`);
}

if (spawnSync('cargo', ['--version'], { stdio: 'ignore' }).status !== 0) {
    fail('Hiányzik a Rust. Telepítsd innen, majd nyiss új terminált: https://rustup.rs');
}

// npm is a script on Windows, so it needs a shell there.
if (!existsSync(join(root, 'node_modules'))) {
    run('Csomagok telepítése…', 'npm ci', [], { shell: true });
}

run('Felület összeállítása…', 'npm run build', [], { shell: true });
run('Program fordítása… (az első alkalommal több perc)', 'cargo', ['build', '--release', '--locked']);

// Left behind when the development server is killed, and would send the browser there.
rmSync(join(root, 'public', 'hot'), { force: true });

if (!existsSync(join(root, '.env'))) {
    run('Beállítások létrehozása…', binary, ['key:generate']);
}

run('Adatbázis frissítése…', binary, ['migrate', '--force'], { env });

const server = spawn(binary, [], { cwd: root, env, stdio: 'inherit' });

server.on('error', (error) => fail(`Az alkalmazás nem indult el: ${error.message}`));
server.on('exit', (code) => process.exit(code ?? 0));

// Ctrl+C reaches the server too, so this script only waits for it to finish.
process.on('SIGINT', () => {});
process.on('SIGTERM', () => server.kill('SIGTERM'));

for (let attempt = 0; attempt < 100; attempt++) {
    if (await isUp()) {
        console.log(`\nA Hallatlan fut: ${url}\nLeállítás: Ctrl+C`);
        openBrowser();
        break;
    }

    await new Promise((resolve) => setTimeout(resolve, 100));
}
