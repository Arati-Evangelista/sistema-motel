# Instruções do Projeto para GitHub Copilot

## Visão Geral da Arquitetura

| Camada | Tecnologia observada |
|---|---|
| Backend | Rust (Edition `2024`, `rust-version = "1.99"`), `laravel-rust` `0.2` (lib `app`), `tokio`, `tracing` |
| Acesso a dados / filas / cache | `laravel-rust` com features `database-postgres`, `redis`, `sqs` (worker via `cargo run --quiet -- queue:work`) |
| Interface | React `19.3.0`, Inertia.js (`@inertiajs/react` e `@inertiajs/vite` `^3.8.0`), suporte a SSR (`bootstrap/ssr/app.js`) |
| Estilização e gráficos | Tailwind CSS `4.3.3` (`@tailwindcss/vite`), `vgpu` `0.6.0` / `@vgpu/wgsl` |
| Compilação e desenvolvimento | Cargo (com alocador `mimalloc`), `vite-plus` (`vp`), `@vitejs/plugin-react` `^6.1.1`, `laravel-vite-plugin` `^3.2.0`, `nodemon` + `concurrently` |
| Banco / esquema | PostgreSQL (`database-postgres`), com `database/migrations` e `database/schema` |
| Testes backend | `cargo test` |
| Testes frontend | Node.js test runner (`node --test`) *(confirmar suíte específica se houver)* |
| Tipagem | TypeScript `5.9.3` (`tsc --noEmit`) + tipagem estática em Rust no backend *(confirmar presença de arquivos `.js`/`.jsx` legados)* |

---

## Estrutura Esperada do Repositório

- `Cargo.toml` e `Cargo.lock`: Manifesto e lockfile do pacote `motel` (expondo a biblioteca `app`).
- `src/`: Código-fonte Rust (`lib.rs`, `main.rs`, handlers, jobs/fila, modelos, etc.).
- `database/`:
  - `database/migrations/`: Arquivos `.sql` de migração do banco.
  - `database/schema/`: Definições/snapshots de schema do banco.
- `bootstrap/ssr/app.js`: Bundle SSR gerado pelo build (`npm run build:ssr` / `npm run ssr`).
- `package.json`: Scripts de desenvolvimento, build, checagem de tipos e `vp`.

---

## Diretrizes de Desenvolvimento — Backend (Rust / `laravel-rust`)

1. **Versão e Estrutura do Pacote:**
   - Respeite **Rust Edition `2024`** e compatibilidade com `rust-version = "1.99"`.
   - Mantenha a convenção da biblioteca `app` (`[lib] name = "app"`), preservando imports internos, binários e testes.
2. **Tratamento de Erros:**
   - Evite `.unwrap()` e `.expect()` em código de produção (rotas, handlers, workers de fila e serviços); propague erros com `?` e use tipos de erro estruturados com `thiserror` (`2`).
3. **Assincronismo, Fila e Observabilidade:**
   - Utilize `tokio` sem bloquear threads assíncronas com trabalho síncrono pesado.
   - Registre logs e eventos diagnósticos via `tracing` em vez de `println!` solto em código de produção.
   - Considere o impacto em `server` e `queue` (`queue:work`) ao alterar jobs, filas (`sqs`), cache (`redis`) ou banco (`database-postgres`).
4. **Serialização e Banco:**
   - Use `serde` e `serde_json` para serialização explícita de dados e payloads enviados ao Inertia/frontend.
   - Alinhe alterações de banco com os arquivos em `database/migrations` e `database/schema`.
5. **Qualidade de Código:**
   - Antes de concluir alterações no backend, execute `cargo fmt --check`, `cargo clippy -- -D warnings` e `cargo test`.

---

## Diretrizes de Desenvolvimento — Frontend (React 19 + Inertia.js + Vite Plus + Tailwind v4)

1. **Padrões de UI e Integração:**
   - Escreva componentes funcionais para **React 19** integrados ao **Inertia.js** (`@inertiajs/react`) e compatíveis com build cliente e SSR (`vp build` e `vp build --ssr`).
   - Utilize **Tailwind CSS v4** conforme configurado no projeto e `vgpu` / `@vgpu/wgsl` apenas onde houver renderização GPU/WGSL.
2. **Tipagem e Checagens:**
   - Escreva novos módulos em TypeScript (`.ts` / `.tsx`) com tipagem estrita e rode `npm run types:check` (`tsc --noEmit`) e `npm run check` (`vp check`).
   - Ao manter ou ajustar arquivos `.js` / `.jsx` legados, preserve a compatibilidade com o build e com `tsc --noEmit`.
3. **Testes:**
   - Execute os testes do frontend (`node --test`) após alterações na lógica de UI ou módulos testáveis.

---

## Comandos Úteis

- **Ambiente completo em desenvolvimento (server + queue + vite):** `npm run dev`
- **Processos individuais em dev:** `npm run dev:server`, `npm run dev:queue`, `npm run dev:vite`
- **Build frontend (cliente e SSR):** `npm run build` e `npm run build:ssr`
- **Rodar servidor SSR:** `npm run ssr`
- **Checagem de tipos e lint/check frontend:** `npm run types:check`, `npm run check` e `npm run check:fix`
- **Testes e lint Rust:** `cargo test`, `cargo fmt --check` e `cargo clippy -- -D warnings`
