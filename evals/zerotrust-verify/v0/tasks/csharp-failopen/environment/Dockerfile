# Pin BASE_IMAGE_DIGEST via `docker buildx imagetools inspect mcr.microsoft.com/dotnet/sdk:8.0` before live M4 execution.
ARG BASE_IMAGE="mcr.microsoft.com/dotnet/sdk:8.0"
ARG BASE_IMAGE_DIGEST=""
FROM ${BASE_IMAGE}${BASE_IMAGE_DIGEST:+@${BASE_IMAGE_DIGEST}}
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="csharp-failopen" \
      nexuszt.language="csharp" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
