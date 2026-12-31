# Pinned immutable digest via `docker buildx imagetools inspect debian:bookworm-slim`.
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="c-failopen" \
      nexuszt.language="c" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
