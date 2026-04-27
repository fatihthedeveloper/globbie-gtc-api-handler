podman build -t gtc-lambda .
podman run --rm --name gtc-api-handler-app `
    -p 8080:8080 `
    -e JWT_SECRET=<jwt_secret> `
    -e GITHUB_CLIENT_ID=<github_client_id> `
    -e GITHUB_CLIENT_SECRET=<github_client_secret> `
    gtc-lambda
