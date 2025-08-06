#!/bin/bash

# GitHub Setup Script for TC_PickMeApply

echo "Setting up GitHub repository for TC_PickMeApply..."

# Check if git is installed
if ! command -v git &> /dev/null; then
    echo "Git is not installed. Please install Git and try again."
    exit 1
fi

# Initialize git repository
echo "Initializing Git repository..."
git init

# Add all files to staging
echo "Adding files to staging..."
git add .

# Create initial commit
echo "Creating initial commit..."
git commit -m "Initial commit: TC_PickMeApply - Automated Job Application Tool"

# Check if GitHub CLI is installed
if command -v gh &> /dev/null; then
    echo "GitHub CLI detected. Using it to create repository..."
    
    # Create repository on GitHub
    gh repo create ThunderConstellations/tc_pickmeapply --public --source=. --remote=origin --push
    
    echo "Repository created successfully on GitHub!"
else
    echo "GitHub CLI not found. Please create the repository manually on GitHub and run the following commands:"
    echo ""
    echo "git branch -M main"
    echo "git remote add origin https://github.com/ThunderConstellations/tc_pickmeapply.git"
    echo "git push -u origin main"
    echo ""
    echo "After creating the repository on GitHub, run the above commands to push your code."
fi

# Create and push tags
echo "Creating and pushing tags..."
git tag -a v0.1.0 -m "Initial release with Chicago-specific job boards and application tracking"
git push origin v0.1.0

echo "GitHub setup complete!"
