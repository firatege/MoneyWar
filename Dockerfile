# ── Stage 1: Rust build ──────────────────────────────────────────────────────
#
# Cargo.toml'daki `rust-version` (MSRV, şu an 1.88) bu sürümün **altına**
# inemez. 1.86'dayken sessiz bir tuzaktı: let-chain sözdizimi (1.88'de
# stabil) lokalde derleniyor ama deploy anında image build'inde patlıyordu.
FROM rust:1.96-bookworm AS rust-builder

WORKDIR /app
# Derleme daemon'da çalıştığı için `nice` işlemez; proje kuralı en çok 6 iş
# parçacığı. Bu aşamadaki iki cargo komutu da bunu okur.
ENV CARGO_BUILD_JOBS=6
COPY . .
RUN cargo build --release -p moneywar-web
# Şirket oyununun salt okunur sayfaları (/sirketler/): imaj yapılırken bir kez
# üretilir, pod'da hesap yapılmaz (docs/live-and-logging-plan.md, 3.1).
RUN cargo run --release -p moneywar-companies --bin company-report -- \
    site /app/target/companies/sirketler

# ── Stage 2: Frontend build ───────────────────────────────────────────────────
FROM node:22-bookworm-slim AS frontend-builder

WORKDIR /app/web
COPY web/package.json web/package-lock.json ./
RUN npm ci --ignore-scripts
COPY web/ ./
RUN npm run build

# ── Stage 3: Statik dosyaları önceden sıkıştır ───────────────────────────────
#
# Pod'un işlemcisi deploy sonrası şirket kaydına gidiyor; anında sıkıştırma o
# arada aç kalıp 1,9 MB'lık sayfayı dakikalarca bekletiyordu. Büyük statik
# dosyaların `.br` ve `.gz` kardeşleri burada bir kez üretilir, sunucu onları
# olduğu gibi verir (crates/moneywar-web/src/serve.rs). Bütün dosyalar bu tek
# RUN'da, düz dosyalar son halini aldıktan sonra sıkıştırılır: düz dosyadan
# eski bir kardeş imaja giremez (sunucu ayrıca bayat kardeşi reddeder).
FROM debian:bookworm-slim AS static-compress

RUN apt-get update \
    && apt-get install -y --no-install-recommends brotli \
    && rm -rf /var/lib/apt/lists/*

COPY --from=frontend-builder /app/web/dist /static
COPY --from=rust-builder /app/target/companies/sirketler /static/sirketler
RUN find /static -type f -size +1k \
        \( -name '*.html' -o -name '*.js' -o -name '*.css' -o -name '*.svg' \
           -o -name '*.json' -o -name '*.txt' \) \
        -exec brotli --best --keep --force {} + \
        -exec gzip --best --keep --force --no-name {} + \
    && find /static -name '*.br' | wc -l

# ── Stage 4: Runtime ──────────────────────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=rust-builder /app/target/release/moneywar-web /usr/local/bin/moneywar-web
COPY --from=static-compress /static /app/web/dist

RUN mkdir -p /app/debug

EXPOSE 8080

ENV RUST_LOG=info

CMD ["/usr/local/bin/moneywar-web"]
