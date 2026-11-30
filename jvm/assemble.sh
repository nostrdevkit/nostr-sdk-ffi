#!/bin/bash

set -exuo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MAIN_DIR="${SCRIPT_DIR}/lib/src/main"
KOTLIN_DIR="${MAIN_DIR}/kotlin"
RESOURCE_DIR="${MAIN_DIR}/resources"
TARGET_DIR="${SCRIPT_DIR}/../target"

# Clean
rm -rf "${MAIN_DIR}"

# Copy apple binaries
mkdir -p "${RESOURCE_DIR}/darwin-x86-64/"
mkdir -p "${RESOURCE_DIR}/darwin-aarch64/"
cp "${TARGET_DIR}/x86_64-apple-darwin/release/libnostr_sdk_ffi.dylib" "${RESOURCE_DIR}/darwin-x86-64/"
cp "${TARGET_DIR}/aarch64-apple-darwin/release/libnostr_sdk_ffi.dylib" "${RESOURCE_DIR}/darwin-aarch64/"

# Copy linux glibc binaries
mkdir -p "${RESOURCE_DIR}/linux-x86-64/"
mkdir -p "${RESOURCE_DIR}/linux-aarch64/"
cp "${TARGET_DIR}/x86_64-unknown-linux-gnu/release/libnostr_sdk_ffi.so" "${RESOURCE_DIR}/linux-x86-64/"
cp "${TARGET_DIR}/aarch64-unknown-linux-gnu/release/libnostr_sdk_ffi.so" "${RESOURCE_DIR}/linux-aarch64/"

# Copy linux musl binaries
mkdir -p "${RESOURCE_DIR}/linux-x86-64-musl/"
mkdir -p "${RESOURCE_DIR}/linux-aarch64-musl/"
cp "${TARGET_DIR}/x86_64-unknown-linux-musl/release/libnostr_sdk_ffi.so" "${RESOURCE_DIR}/linux-x86-64-musl/"
cp "${TARGET_DIR}/aarch64-unknown-linux-musl/release/libnostr_sdk_ffi.so" "${RESOURCE_DIR}/linux-aarch64-musl/"

# Copy FreeBSD binaries
mkdir -p "${RESOURCE_DIR}/freebsd-x86-64/"
mkdir -p "${RESOURCE_DIR}/freebsd-aarch64/"
cp "${TARGET_DIR}/x86_64-unknown-freebsd/release/libnostr_sdk_ffi.so" "${RESOURCE_DIR}/freebsd-x86-64/"
cp "${TARGET_DIR}/aarch64-unknown-freebsd/release/libnostr_sdk_ffi.so" "${RESOURCE_DIR}/freebsd-aarch64/"

# Copy windows binaries
mkdir -p "${RESOURCE_DIR}/win32-x86-64/"
mkdir -p "${RESOURCE_DIR}/win32-aarch64/"
cp "${TARGET_DIR}/x86_64-pc-windows-msvc/release/nostr_sdk_ffi.dll" "${RESOURCE_DIR}/win32-x86-64/"
cp "${TARGET_DIR}/aarch64-pc-windows-msvc/release/nostr_sdk_ffi.dll" "${RESOURCE_DIR}/win32-aarch64/"

# Debug
ls -l "${TARGET_DIR}/uniffi/jvm-kotlin/"

# Copy Kotlin bindings
mkdir -p "${KOTLIN_DIR}"
cp -R "${TARGET_DIR}/uniffi/jvm-kotlin/." "${KOTLIN_DIR}"

# Build JAR
"${SCRIPT_DIR}/gradlew" jar
