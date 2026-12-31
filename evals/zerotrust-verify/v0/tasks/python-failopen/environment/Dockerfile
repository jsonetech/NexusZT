# Pinned immutable digest via `docker buildx imagetools inspect python:3.12-slim`.
FROM python:3.12-slim@sha256:df5f432ededef71dda688441d1e57f631b2427541ac6cce5cf65da41745d3f76
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="python-failopen" \
      nexuszt.language="python" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
