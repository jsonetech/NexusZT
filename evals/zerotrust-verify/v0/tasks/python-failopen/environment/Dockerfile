# Pin BASE_IMAGE_DIGEST via `docker buildx imagetools inspect python:3.12-slim` before live M4 execution.
ARG BASE_IMAGE="python:3.12-slim"
ARG BASE_IMAGE_DIGEST=""
FROM ${BASE_IMAGE}${BASE_IMAGE_DIGEST:+@${BASE_IMAGE_DIGEST}}
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="python-failopen" \
      nexuszt.language="python" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
