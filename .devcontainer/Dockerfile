FROM mcr.microsoft.com/devcontainers/rust:2-1-trixie

COPY --from=ghcr.io/j178/prek:0.6 /prek /usr/local/bin/prek

RUN apt-get update && \
    apt-get install -y --no-install-recommends gnuplot && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/*
