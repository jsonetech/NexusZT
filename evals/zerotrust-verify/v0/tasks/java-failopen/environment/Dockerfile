# Pinned immutable digest via `docker buildx imagetools inspect eclipse-temurin:21-jdk-alpine`.
FROM eclipse-temurin:21-jdk-alpine@sha256:c07bb82e004a166b5d3d63b84ad70e2e822f228505e2e0c0b8dfdc2890d22f13
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="java-failopen" \
      nexuszt.language="java" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
