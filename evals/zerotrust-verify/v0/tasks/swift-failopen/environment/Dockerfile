# Pin BASE_IMAGE_DIGEST via `docker buildx imagetools inspect swift:6.0-slim` before live M4 execution.
ARG BASE_IMAGE="swift:6.0-slim"
ARG BASE_IMAGE_DIGEST=""
FROM ${BASE_IMAGE}${BASE_IMAGE_DIGEST:+@${BASE_IMAGE_DIGEST}}
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="swift-failopen" \
      nexuszt.language="swift" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
