#!/usr/bin/env bash
set -e

echo "========================================================"
echo "  ProjectCraft - Save and Push to GitHub Repository"
echo "========================================================"
echo ""

read -p "Enter your GitHub Repository URL (e.g. https://github.com/user/repo.git): " REPO_URL

if [ -z "$REPO_URL" ]; then
    echo "[ERROR] No repository URL provided. Aborting."
    exit 1
fi

echo ""
echo "[1/5] Initializing Git repository..."
git init

echo "[2/5] Staging files..."
git add .

echo "[3/5] Creating initial commit..."
git commit -m "Initial commit of ProjectCraft project management application"

echo "[4/5] Setting main branch..."
git branch -M main

echo "[5/5] Adding remote and pushing..."
git remote remove origin 2>/dev/null || true
git remote add origin "$REPO_URL"
git push -u origin main

echo ""
echo "========================================================"
echo "  Successfully pushed ProjectCraft to GitHub!"
echo "========================================================"
