FROM node:22-alpine AS assets
WORKDIR /src
RUN corepack enable
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN pnpm run build

FROM rust:1 AS binary
WORKDIR /src
COPY . .
RUN cargo build --release --locked && cp target/release/app /out-app

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl tzdata \
    && rm -rf /var/lib/apt/lists/* && useradd --system --no-create-home app
WORKDIR /app
COPY --from=binary /out-app ./app
COPY public ./public
COPY resources/views ./resources/views
COPY --from=assets /src/public/build ./public/build
COPY docker/entrypoint.sh /usr/local/bin/entrypoint
RUN mkdir -p storage/app storage/logs && chown -R app:app storage && chmod +x /usr/local/bin/entrypoint
USER app
# No database default here: process variables beat a mounted .env, so DATABASE_URL must come from the deploy.
ENV APP_ENV=production APP_DEBUG=false LOG_CHANNEL=stderr SERVER_HOST=0.0.0.0 SERVER_PORT=8000 \
    RUN_MIGRATIONS=true
EXPOSE 8000
# Traefik only routes to a healthy container: probe every 2s while starting, or a redeploy sits dark until the first 30s check.
HEALTHCHECK --interval=30s --timeout=3s --start-period=60s --start-interval=2s --retries=3 CMD curl -fsS http://127.0.0.1:8000/up || exit 1
# The catalogue is a mirror: migrate, then the sync-projects tick refills it on boot.
ENTRYPOINT ["entrypoint"]
CMD ["serve"]
