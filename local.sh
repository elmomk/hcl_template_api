#!/bin/bash

# This script simulates the K8s Init Container + Shared Volume pattern using Docker.
# It allows you to test the containerized interaction locally.

APP_IMAGE="kratix-hcl-generator:local"
VOLUME_NAME="kratix-shared-repo"
NETWORK_NAME="kratix-net"

# Cleanup previous run
echo "Cleaning up..."
docker rm -f kratix-api kratix-init 2>/dev/null
docker volume rm $VOLUME_NAME 2>/dev/null
docker network rm $NETWORK_NAME 2>/dev/null

# Setup
docker network create $NETWORK_NAME
docker volume create $VOLUME_NAME

echo "Building App Image..."
docker build -t $APP_IMAGE .

echo "Starting Init Container Simulation (Clone)..."
# We simulate the git clone using alpine/git
# NOTE: For this test, we clone a public repo or you can swap the URL
docker run --rm \
  -v $VOLUME_NAME:/repo \
  alpine/git \
  clone https://github.com/octocat/Hello-World.git /repo

echo "Starting Main Container..."
docker run -d \
  --name kratix-api \
  --network $NETWORK_NAME \
  -v $VOLUME_NAME:/repo \
  -e GIT_REPO_PATH="/repo" \
  -e GITLAB_TOKEN="mock-token" \
  -p 3000:3000 \
  $APP_IMAGE

echo "Container running on port 3000."
echo "Logs:"
sleep 2
docker logs kratix-api

echo "To test: curl -X POST http://localhost:3000/generate ..."
