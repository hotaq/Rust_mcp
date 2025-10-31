#!/usr/bin/env python3
"""
Integration test for the macOS MCP Server Configuration System

This test demonstrates that the security policy configuration system is working
by testing various configuration loading scenarios.
"""

import subprocess
import sys
import tempfile
import os
import json

def run_command(cmd):
    """Run a command and return the result"""
    try:
        result = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=30)
        return result.returncode == 0, result.stdout, result.stderr
    except subprocess.TimeoutExpired:
        return False, "", "Command timed out"

def test_default_config_creation():
    """Test creating default configuration files"""
    print("🧪 Testing default configuration creation...")

    with tempfile.TemporaryDirectory() as temp_dir:
        success, stdout, stderr = run_command(f"./target/debug/macos-mcp-server --config-dir {temp_dir} --create-defaults")

        if success:
            # Check if config files were created
            config_path = os.path.join(temp_dir, "config.toml")
            policies_path = os.path.join(temp_dir, "security_policies.toml")

            if os.path.exists(config_path) and os.path.exists(policies_path):
                print("✅ Default configuration files created successfully")

                # Read and validate config content
                with open(config_path, 'r') as f:
                    content = f.read()
                    if "[server]" in content and "[security]" in content:
                        print("✅ Configuration file has expected structure")
                    else:
                        print("❌ Configuration file missing expected sections")
                        return False

                return True
            else:
                print(f"❌ Configuration files not found in {temp_dir}")
                return False
        else:
            print(f"❌ Failed to create default config: {stderr}")
            return False

def test_server_with_default_config():
    """Test server startup with default configuration"""
    print("\n🧪 Testing server startup with default configuration...")

    # Test with --default-config flag
    success, stdout, stderr = run_command("timeout 5 ./target/debug/macos-mcp-server --default-config")

    if "Starting macOS MCP Server" in stdout and "Configuration validation passed" in stdout:
        print("✅ Server started successfully with default configuration")
        return True
    else:
        print(f"❌ Server startup failed or unexpected output: {stderr}")
        return False

def test_config_validation():
    """Test configuration validation"""
    print("\n🧪 Testing configuration validation...")

    success, stdout, stderr = run_command("cargo test config::manager::tests::test_config_validation")

    if "test_config_validation" in stdout and "ok" in stdout:
        print("✅ Configuration validation tests passed")
        return True
    else:
        print(f"❌ Configuration validation tests failed: {stderr}")
        return False

def main():
    """Run all integration tests"""
    print("🚀 Starting macOS MCP Server Configuration Integration Tests\n")

    # Build the project first
    print("🔨 Building the project...")
    success, _, stderr = run_command("cargo build")
    if not success:
        print(f"❌ Build failed: {stderr}")
        sys.exit(1)
    print("✅ Build successful\n")

    tests = [
        test_config_validation,
        test_default_config_creation,
        test_server_with_default_config,
    ]

    passed = 0
    total = len(tests)

    for test in tests:
        try:
            if test():
                passed += 1
        except Exception as e:
            print(f"❌ Test failed with exception: {e}")

    print(f"\n📊 Test Results: {passed}/{total} tests passed")

    if passed == total:
        print("🎉 All tests passed! Security policy configuration system is working correctly.")
        return True
    else:
        print("❌ Some tests failed. Check the output above for details.")
        return False

if __name__ == "__main__":
    success = main()
    sys.exit(0 if success else 1)