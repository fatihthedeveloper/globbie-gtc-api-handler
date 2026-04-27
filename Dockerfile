# --- Build Stage ---
FROM rust:1.95-bookworm AS builder

WORKDIR /usr/src/app
COPY . .

# Build the release binary
RUN cargo build --release

# --- Runtime Stage ---
FROM public.ecr.aws/lambda/provided:al2023

# Rename your binary to 'bootstrap' so Lambda knows to run it
COPY --from=builder /usr/src/app/target/release/gtc-api-handler ${LAMBDA_RUNTIME_DIR}/bootstrap

# This is the "entrypoint" for the local Emulator (RIE)
# In production Lambda, this value is actually ignored, but required for local testing
CMD [ "bootstrap" ]