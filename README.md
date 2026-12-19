# RustDiskReclaimer

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)
![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Linux-lightgrey)

> Find regenerable build and dependency folders across your repos and see how much disk they use.

**RustDiskReclaimer** is a Rust port of my Python tool [DiskReclaimer](https://github.com/SUDARSHANCHAUDHARI/DiskReclaimer). It has the same flags and the same output. It walks the folder tree and measures sizes on all CPU cores, so big repo collections scan much faster.

## Overview

Old projects leave `node_modules`, `build`, `Pods` and friends behind, and they add up to many gigabytes. This tool finds them, groups them by type, and lists the largest ones. It only reports by default. Nothing is deleted unless you pass `--purge` and then confirm.

## Features

- Finds `node_modules`, `build`, `.gradle`, `DerivedData`, `Pods`, `.next`, `dist` and `.dart_tool`.
- Parallel folder walk and size measurement (rayon).
- Summary by folder type, then a list of the largest folders.
- Dry run by default. Nothing is deleted without `--purge`.
- `--purge` shows the list and asks you to type `yes` before deleting.
- `--purge` skips any folder that contains git-tracked files, so a committed `dist/` is safe.
- Never follows symlinks and never deletes through one.
- `--yes` skips the prompt for scripts.

## Usage

```bash
cargo build --release

./target/release/diskreclaimer                    # scan and report (dry run), default root
./target/release/diskreclaimer --root PATH        # scan another folder
./target/release/diskreclaimer --top 10           # show the 10 largest folders
./target/release/diskreclaimer --purge            # delete after showing the list and typing yes
./target/release/diskreclaimer --purge --yes      # delete without the prompt
./target/release/diskreclaimer --about
```

The default root is `~/SUDARSHAN_CODE/sudarshan_repos`, the same as the Python tool.

## Requirements

- Rust 1.75 or newer
- `git` on the PATH (only used by `--purge` to skip tracked folders)

## Tech Stack

- Rust 2021
- clap for the command line
- rayon for the parallel walk

## License

MIT © 2026 Sudarshan Kishor Chaudhari (SudarshanTechLabs) — see [LICENSE](LICENSE).

---

## About

I'm Sudarshan Kishor Chaudhari, a Senior Quality Engineer, Test Automation specialist, and AI systems builder based in Bangkok, Thailand.

I have 13+ years of experience in software quality engineering, working across SaaS, fintech, gaming, web, mobile, cloud, and digital signage platforms. My background combines hands-on test automation with QA leadership, test strategy, CI/CD, release quality, production investigation, and cross-platform validation.

Alongside my professional QA career, I run [SudarshanTechLabs](https://sudarshantechlabs.com/), my independent engineering and product lab where I design, build, test, and ship software across Android, web, AI, cybersecurity, developer tooling, and cross-platform applications.

### What I work on

- ⚙️ **Quality Engineering & Test Automation** — Playwright, Selenium, Cypress, Appium, API testing, automation frameworks, end-to-end testing, CI/CD, release gates, GitHub Actions, risk-based testing, and production validation
- 🤖 **AI Systems & Automation** — AI agents, multi-agent orchestration, MCP servers, AI-assisted QA, prompt tooling, developer workflows, automation systems, and Claude Code plugins
- 📱 **Mobile & Cross-Platform Applications** — Android applications built with Kotlin and Jetpack Compose, Google Play releases, automated build and publishing pipelines, and cross-platform development spanning iOS, web, Windows, and macOS
- 🌐 **Web Applications & Platforms** — Full-stack applications using Next.js, TypeScript, Firebase, Cloudflare, REST APIs, and modern web infrastructure
- 🛠️ **Developer Tooling & CLI Engineering** — Rust, Python, TypeScript, CLI utilities, multi-repository tooling, build automation, release tooling, and engineering productivity systems
- 🛡️ **Cybersecurity & Observability** — Threat detection, log analysis, security auditing, vulnerability assessment, monitoring, and security-focused developer tools
- 📺 **Digital Signage & Device Platforms** — Content validation, playback testing, device compatibility, production investigation, monitoring, and QA across diverse hardware and operating-system environments

My work sits at the intersection of quality engineering, automation, AI, and software development. I approach products with a QA mindset from the beginning: understanding failure modes, designing for testability, automating repetitive work, and building release confidence into the engineering process.

Through SudarshanTechLabs, I also build products and tools from idea to production, covering architecture, development, testing, CI/CD, release automation, monitoring, and ongoing maintenance.

🌐 [sudarshantechlabs.com](https://sudarshantechlabs.com/) · 💼 [LinkedIn](https://linkedin.com/in/sudarshan-chaudhari) · 🐙 [GitHub](https://github.com/SUDARSHANCHAUDHARI) · ✉️ [sunny.sudarshan@gmail.com](mailto:sunny.sudarshan@gmail.com)
