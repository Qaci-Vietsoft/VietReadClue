# Ảnh chạy máy chủ ReadClue trên cloud (Azure Container Apps), làm giống VietNotion. Giao diện web
# phục vụ riêng ở Cloudflare Pages (deploy/pages), chuyển /api/* sang máy chủ này.
# Migration nhúng sẵn trong binary, chạy khi máy chủ khởi động.
#
# Biên dịch chéo, không giả lập trình biên dịch Rust trên Mac ARM:
#   docker buildx build --platform linux/amd64 -t <ảnh> .
FROM --platform=$BUILDPLATFORM rust:1.100-bookworm AS build
ARG TARGETARCH
WORKDIR /app
RUN set -eu; \
    case "$TARGETARCH" in \
      amd64) triple=x86_64-unknown-linux-gnu; gcc=x86-64-linux-gnu ;; \
      arm64) triple=aarch64-unknown-linux-gnu; gcc=aarch64-linux-gnu ;; \
      *) echo "kiến trúc chưa hỗ trợ: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    echo "$triple" > /target; \
    if [ "$(rustc -vV | sed -n 's/^host: //p')" != "$triple" ]; then \
      apt-get update && apt-get install -y --no-install-recommends "gcc-$gcc" "libc6-dev-$TARGETARCH-cross"; \
      rustup target add "$triple"; \
    fi
COPY . .
RUN set -eu; triple="$(cat /target)"; \
    export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
           CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc \
           CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
           CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc; \
    if [ "$(rustc -vV | sed -n 's/^host: //p')" = "$triple" ]; then \
      unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER CC_x86_64_unknown_linux_gnu \
            CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER CC_aarch64_unknown_linux_gnu; \
    fi; \
    cargo build --release --locked --target "$triple" --bin server; \
    mkdir -p /out && cp "target/$triple/release/server" /out/

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 readclue
COPY --from=build /out/server /usr/local/bin/readclue-server
USER readclue
# Mã phiên bản /api/health trả về (cd.yml truyền mã commit ngắn); đặt READCLUE_VERSION trên
# container app thì đè lên.
ARG READCLUE_VERSION=dev
ENV READCLUE_ADDR=0.0.0.0:8080 READCLUE_VERSION=$READCLUE_VERSION
EXPOSE 8080
CMD ["readclue-server"]
