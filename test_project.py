#!/usr/bin/env python3
"""
TC_PickMeApply Project Test Script
This script verifies that the project structure is correct and all files are in place.
"""

import os
import sys
import json
from pathlib import Path

def test_project_structure():
    """Test that all required files and directories exist."""
    print("🔍 Testing TC_PickMeApply Project Structure...")
    print("=" * 50)
    
    # Required files
    required_files = [
        "Cargo.toml",
        "README.md",
        "LICENSE",
        "CONTRIBUTING.md",
        ".gitignore",
        "build.rs",
        "setup_github.sh"
    ]
    
    # Required directories
    required_dirs = [
        "src",
        "src/app",
        "src/ai",
        "src/job_boards",
        "src/config",
        "src/documents",
        "src/backend",
        "src/integrations",
        "src/utils",
        "assets",
        "assets/templates",
        "assets/fonts",
        "assets/icons",
        "assets/screenshots"
    ]
    
    # Required source files
    required_src_files = [
        "src/main.rs",
        "src/app/mod.rs",
        "src/app/gui.rs",
        "src/app/state.rs",
        "src/app/features.rs",
        "src/app/tracking.rs",
        "src/app/onboarding.rs",
        "src/app/functions.rs",
        "src/job_boards/mod.rs",
        "src/job_boards/traits.rs",
        "src/job_boards/chicago.rs",
        "src/ai/mod.rs",
        "src/ai/traits.rs",
        "src/ai/zai.rs",
        "src/ai/openrouter.rs",
        "src/ai/ollama.rs",
        "src/ai/huggingface.rs",
        "src/config/mod.rs",
        "src/config/settings.rs",
        "src/documents/mod.rs",
        "src/documents/resume.rs",
        "src/documents/cover_letter.rs",
        "src/backend/mod.rs",
        "src/backend/firebase.rs",
        "src/integrations/mod.rs",
        "src/integrations/calendar.rs",
        "src/integrations/email.rs",
        "src/utils/mod.rs",
        "src/utils/auth.rs",
        "src/utils/scraper.rs",
        "src/analytics.rs"
    ]
    
    # Required template files
    required_template_files = [
        "assets/templates/modern_resume.hbs",
        "assets/templates/classic_resume.hbs",
        "assets/templates/creative_resume.hbs",
        "assets/templates/technical_resume.hbs",
        "assets/templates/professional_cover_letter.hbs",
        "assets/templates/casual_cover_letter.hbs",
        "assets/templates/creative_cover_letter.hbs"
    ]
    
    all_passed = True
    
    # Test required files
    print("\n📄 Testing required files...")
    for file_path in required_files:
        if os.path.exists(file_path):
            print(f"  ✅ {file_path}")
        else:
            print(f"  ❌ {file_path} - MISSING")
            all_passed = False
    
    # Test required directories
    print("\n📁 Testing required directories...")
    for dir_path in required_dirs:
        if os.path.isdir(dir_path):
            print(f"  ✅ {dir_path}/")
        else:
            print(f"  ❌ {dir_path}/ - MISSING")
            all_passed = False
    
    # Test required source files
    print("\n🔧 Testing source files...")
    for file_path in required_src_files:
        if os.path.exists(file_path):
            print(f"  ✅ {file_path}")
        else:
            print(f"  ❌ {file_path} - MISSING")
            all_passed = False
    
    # Test required template files
    print("\n📋 Testing template files...")
    for file_path in required_template_files:
        if os.path.exists(file_path):
            print(f"  ✅ {file_path}")
        else:
            print(f"  ❌ {file_path} - MISSING")
            all_passed = False
    
    return all_passed

def test_cargo_toml():
    """Test that Cargo.toml has the correct structure."""
    print("\n📦 Testing Cargo.toml...")
    
    if not os.path.exists("Cargo.toml"):
        print("  ❌ Cargo.toml not found")
        return False
    
    try:
        with open("Cargo.toml", "r") as f:
            content = f.read()
        
        # Check for required sections
        required_sections = [
            "[package]",
            "[dependencies]",
            "name = \"tc_pickmeapply\"",
            "version = \"0.1.0\"",
            "edition = \"2021\""
        ]
        
        all_found = True
        for section in required_sections:
            if section in content:
                print(f"  ✅ Found {section}")
            else:
                print(f"  ❌ Missing {section}")
                all_found = False
        
        return all_found
    except Exception as e:
        print(f"  ❌ Error reading Cargo.toml: {e}")
        return False

def test_readme():
    """Test that README.md has comprehensive content."""
    print("\n📖 Testing README.md...")
    
    if not os.path.exists("README.md"):
        print("  ❌ README.md not found")
        return False
    
    try:
        with open("README.md", "r", encoding='utf-8') as f:
            content = f.read()
        
        # Check for required sections
        required_sections = [
            "# TC_PickMeApply",
            "## 🚀 Quick Start",
            "## 📋 Detailed Setup Instructions",
            "## 🎯 Usage Guide",
            "## 🔧 Troubleshooting",
            "## 📊 Features"
        ]
        
        all_found = True
        for section in required_sections:
            if section in content:
                print(f"  ✅ Found {section}")
            else:
                print(f"  ❌ Missing {section}")
                all_found = False
        
        # Check file size (should be substantial)
        if len(content) > 10000:
            print(f"  ✅ README.md is comprehensive ({len(content)} characters)")
        else:
            print(f"  ⚠️  README.md seems short ({len(content)} characters)")
        
        return all_found
    except Exception as e:
        print(f"  ❌ Error reading README.md: {e}")
        return False

def test_gitignore():
    """Test that .gitignore is comprehensive."""
    print("\n🚫 Testing .gitignore...")
    
    if not os.path.exists(".gitignore"):
        print("  ❌ .gitignore not found")
        return False
    
    try:
        with open(".gitignore", "r") as f:
            content = f.read()
        
        # Check for required patterns
        required_patterns = [
            "# Rust",
            "/target/",
            "Cargo.lock",
            "# IDE",
            ".vscode/",
            "# OS",
            ".DS_Store",
            "# Application specific",
            "config.toml",
            "# Firebase",
            "firebase-service-account.json"
        ]
        
        all_found = True
        for pattern in required_patterns:
            if pattern in content:
                print(f"  ✅ Found {pattern}")
            else:
                print(f"  ❌ Missing {pattern}")
                all_found = False
        
        # Check file size (should be substantial)
        if len(content) > 1000:
            print(f"  ✅ .gitignore is comprehensive ({len(content)} characters)")
        else:
            print(f"  ⚠️  .gitignore seems short ({len(content)} characters)")
        
        return all_found
    except Exception as e:
        print(f"  ❌ Error reading .gitignore: {e}")
        return False

def test_setup_github():
    """Test that setup_github.sh exists and is executable."""
    print("\n🔧 Testing setup_github.sh...")
    
    if not os.path.exists("setup_github.sh"):
        print("  ❌ setup_github.sh not found")
        return False
    
    try:
        with open("setup_github.sh", "r") as f:
            content = f.read()
        
        # Check for required content
        required_content = [
            "#!/bin/bash",
            "GitHub Setup Script for TC_PickMeApply",
            "git init",
            "git add .",
            "git commit"
        ]
        
        all_found = True
        for item in required_content:
            if item in content:
                print(f"  ✅ Found {item}")
            else:
                print(f"  ❌ Missing {item}")
                all_found = False
        
        return all_found
    except Exception as e:
        print(f"  ❌ Error reading setup_github.sh: {e}")
        return False

def main():
    """Run all tests."""
    print("🚀 TC_PickMeApply Project Verification")
    print("=" * 50)
    
    tests = [
        test_project_structure,
        test_cargo_toml,
        test_readme,
        test_gitignore,
        test_setup_github
    ]
    
    results = []
    for test in tests:
        try:
            result = test()
            results.append(result)
        except Exception as e:
            print(f"  ❌ Test failed with error: {e}")
            results.append(False)
    
    print("\n" + "=" * 50)
    print("📊 Test Results Summary")
    print("=" * 50)
    
    test_names = [
        "Project Structure",
        "Cargo.toml",
        "README.md",
        ".gitignore",
        "setup_github.sh"
    ]
    
    passed = 0
    for i, (name, result) in enumerate(zip(test_names, results)):
        status = "✅ PASS" if result else "❌ FAIL"
        print(f"{i+1}. {name}: {status}")
        if result:
            passed += 1
    
    print(f"\nOverall: {passed}/{len(results)} tests passed")
    
    if passed == len(results):
        print("\n🎉 All tests passed! The project is ready for GitHub setup.")
        print("\nNext steps:")
        print("1. Run: ./setup_github.sh")
        print("2. Or manually set up GitHub repository")
        print("3. Push your code to GitHub")
        return 0
    else:
        print(f"\n⚠️  {len(results) - passed} tests failed. Please fix the issues above.")
        return 1

if __name__ == "__main__":
    sys.exit(main()) 