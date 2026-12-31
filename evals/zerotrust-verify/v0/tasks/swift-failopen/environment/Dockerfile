# Pinned immutable digest via `docker buildx imagetools inspect swift:6.0-slim`.
FROM swift:6.0-slim@sha256:8ca4bbb0bf9aa0e97f1a3f9e5aa3cd62387479696300c7d652a2897535aab526
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="swift-failopen" \
      nexuszt.language="swift" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
