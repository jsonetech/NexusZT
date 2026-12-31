# Pinned immutable digest via `docker buildx imagetools inspect node:22-alpine`.
FROM node:22-alpine@sha256:83d923b3c7447fd998cbada9d918d67f64efc7375a104f4ce681f0e8cd496400
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="typescript-failopen" \
      nexuszt.language="typescript" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
