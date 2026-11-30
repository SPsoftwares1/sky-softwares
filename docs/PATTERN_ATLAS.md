# Death Knight Pattern Atlas

Research snapshot: 30 November 2026. Star counts indicate popularity/attention, not a guarantee of quality. DK should learn design patterns, not clone source code or branding.

## Selected ecosystem projects

| Reference | Approx. stars in snapshot | Pattern worth studying | Death Knight adaptation |
|---|---:|---|---|
| [build-your-own-x](https://github.com/codecrafters-io/build-your-own-x) | 566k | Learn by implementing understandable systems | DK Forge: build small, inspectable system components as missions |
| [awesome](https://github.com/sindresorhus/awesome) | 545k | Curated discovery and community lists | DK Archive: tagged, evidence-backed resource registry |
| [public-apis](https://github.com/public-apis/public-apis) | 502k | Structured discovery/catalog | DK Registry: plugins, skills, APIs and tool metadata |
| [OpenClaw](https://github.com/openclaw/openclaw) | 395k | Personal agent that performs actions | Necropolis: local-first agent orchestrator with permission gates and audit trail |
| [system-design-primer](https://github.com/donnemartin/system-design-primer) | 380k | Accessible systems education and design tradeoffs | DK Design Lab: learning missions tied to practical systems implementations |
| [developer-roadmap](https://github.com/nilbuild/developer-roadmap) | 373k | Skill maps and guided learning | DK Skill Tree: requirements mapped to milestones and proof |
| [coding-interview-university](https://github.com/jwasham/coding-interview-university) | 365k | Structured self-study and practice | DK Training: interview drills and progress ledger |
| [awesome-selfhosted](https://github.com/awesome-selfhosted/awesome-selfhosted) | 342k | Categorized self-hosting discovery | DK deployment catalog, with risk, cost and deployment notes |
| [obra/superpowers](https://github.com/obra/superpowers) | ~330k | Agent workflow built around composable skills | DK Protocols: plans, tests, review and execution skills |
| [ollama/ollama](https://github.com/ollama/ollama) | ~186k (snapshot varies) | Local model serving | DK Model Station: provider abstraction, local inference adapter |
| [BurntSushi/ripgrep](https://github.com/BurntSushi/ripgrep) | ~70k | Fast, ergonomic CLI, respect filesystem conventions | Crypt CLI polish: predictable commands, filtering, errors, docs and benchmarks |
| [tokio-rs/tokio](https://github.com/tokio-rs/tokio) | ~34k | Reliable async runtime, scheduling and I/O | DK runtime experiments; initially use proven libraries, later isolate benchmarks |

## Patterns that repeatedly matter

1. **Clear user value and low-friction onboarding:** useful commands and concise documentation.
2. **Composable units:** plugins, skills, libraries and interfaces rather than one monolith.
3. **Operational feedback:** logging, error handling, test suites, diagnostics and observability.
4. **Discovery:** registries, indexes, tags and documentation.
5. **Structured workflows:** step-by-step paths, milestones and completion signals.
6. **Performance with evidence:** benchmarks and profiling rather than claims.
7. **Security boundaries:** permissions, explicit approvals, sandboxing and secret hygiene.
8. **Community maintainability:** issue templates, contribution guidelines, CI and release notes.

## What DK will not do

- Copy source code, project branding, documentation or distinctive assets.
- Treat star count as a technical quality metric.
- claim to be equivalent to mature projects.
- Permit an agent to execute arbitrary tools without policy, visibility or user consent.

## References

- Star ranking snapshot: https://moststarred.com/stars
- OpenClaw: https://github.com/openclaw/openclaw
- Superpowers: https://github.com/obra/superpowers
- Tokio: https://github.com/tokio-rs/tokio
- ripgrep: https://github.com/BurntSushi/ripgrep
