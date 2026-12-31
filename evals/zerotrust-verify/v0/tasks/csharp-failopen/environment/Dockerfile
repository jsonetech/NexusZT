# Pinned immutable digest via `docker buildx imagetools inspect mcr.microsoft.com/dotnet/sdk:8.0`.
FROM mcr.microsoft.com/dotnet/sdk:8.0@sha256:1b955f179b02df4f0eb5fadedaa898cbe44d620a64aab52eec72c8e91d1355b5
WORKDIR /workspace
COPY --chown=65534:65534 verifier/ ./verifier/
USER 65534:65534
LABEL nexuszt.task="csharp-failopen" \
      nexuszt.language="csharp" \
      nexuszt.family="failopen" \
      nexuszt.zerotrust_commit="2c4a8f9"
