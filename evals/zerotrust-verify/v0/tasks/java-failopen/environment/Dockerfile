# Pin BASE_IMAGE_DIGEST via `docker buildx imagetools inspect eclipse-temurin:21-jdk-alpine` before live M4 execution.
ARG BASE_IMAGE="eclipse-temurin:21-jdk-alpine"
ARG BASE_IMAGE_DIGEST=""
FROM ${BASE_IMAGE}${BASE_IMAGE_DIGEST:+@${BASE_IMAGE_DIGEST}}
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="java-failopen" \
      nexuszt.language="java" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
