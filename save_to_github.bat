@echo off
echo ========================================================
echo   ProjectCraft - Save and Push to GitHub Repository
echo ========================================================
echo.

set /p REPO_URL="Enter your GitHub Repository URL (e.g. https://github.com/user/repo.git): "

if "%REPO_URL%"=="" (
    echo [ERROR] No GitHub repository URL provided. Aborting.
    pause
    exit /b 1
)

echo.
echo [1/5] Initializing Git repository...
git init

echo [2/5] Staging files...
git add .

echo [3/5] Creating initial commit...
git commit -m "Initial commit of ProjectCraft project management application"

echo [4/5] Setting main branch...
git branch -M main

echo [5/5] Adding remote and pushing...
git remote remove origin 2>nul
git remote add origin %REPO_URL%
git push -u origin main

if %ERRORLEVEL% EQU 0 (
    echo.
    echo ========================================================
    echo   Successfully pushed ProjectCraft to GitHub!
    echo ========================================================
) else (
    echo.
    echo [NOTE] If authentication is needed, use GitHub CLI (gh auth login)
    echo or a GitHub Personal Access Token (PAT).
)

echo.
pause
