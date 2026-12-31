# Pinned immutable digest via `docker buildx imagetools inspect golang:1.24-alpine`.
FROM golang:1.24-alpine@sha256:8bee1901f1e530bfb4a7850aa7a479d17ae3a18beb6e09064ed54cfd245b7191
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="go-quorum" \
      nexuszt.language="go" \
      nexuszt.family="quorum" \
      nexuszt.zerotrust_commit="2c4a8f9"
