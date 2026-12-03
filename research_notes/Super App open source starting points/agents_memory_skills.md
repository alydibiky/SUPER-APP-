# Intelligence core for a local-LLM desktop assistant: agents, memory, skills, routing, MCP, self-improvement (as of 3 Dec 2026)

Method note: licences were read directly from each repo's LICENSE file via raw.githubusercontent.com. Latest version and release dates come from the PyPI JSON API (pypi.org/pypi/{pkg}/json), fetched 2026-12-03. agentskills.io itself was not reachable from this sandbox (DNS blocked), so the spec was read through its GitHub repo and through other projects' docs. Claims marked "(training knowledge, unverified)" were not re-checked live.

## Q1. Comparison per sub-area (repo, function, licence, activity, local-model support, what to reuse)

### Takeaway
Every candidate that was checked has a commercially safe licence (MIT or Apache-2.0). The real differences are dependency weight, how well tool calling works through llama-server, and whether SKILL.md skills are supported natively. Activity is high across the board, except for RouteLLM (dormant since 2024), Aider (last release Feb 2026) and smolagents (last release May 2026).

### Cited Findings

**Licence and activity table** (licence from LICENSE file; version and date from PyPI)

| Sub-area | Repo | What it does | Licence | Latest PyPI release | Local / llama.cpp notes | What to reuse |
|---|---|---|---|---|---|---|
| (b) agent loop | langchain-ai/langgraph | Graph/state-machine agent orchestration | MIT | 1.2.25, 2026-12-01 | Any OpenAI-compatible endpoint via LangChain models | Checkpointing and graph ideas. Heavy dependency tree (LangChain). |
| (b) agent loop + (d) skills | pydantic/pydantic-ai (+ pydantic-ai-harness) | Typed agent framework. The "Harness" add-on has a Skills capability. | MIT | 2.78.0, 2026-12-02 | "Virtually every model and provider", Ollama included. OpenAI-compatible base_url. | Typed tools, structured output, the built-in TestModel for tests, harness `Skills` |
| (b) agent loop | huggingface/smolagents | Minimal agent. Its CodeAgent writes Python actions. | Apache-2.0 | 1.26.0, 2026-05-29 | README has a llama.cpp section. Also LiteLLM and Ollama. | The small ToolCallingAgent loop, MCP ToolCollection. CodeAgent only inside a real sandbox. |
| (b) agent loop | agno-agi/agno | Full agent framework and "AgentOS" platform | Apache-2.0 | 3.3.0, 2026-12-02 | Many providers | An `/improve` loop that returns PRs (pattern). Platform-heavy. |
| (b) agent loop + (d) | openai/openai-agents-python | Lightweight multi-agent SDK with handoffs and guardrails. Has a sandbox harness with skills. | MIT | 0.26.2, 2026-12-01 | "Provider-agnostic, supporting the OpenAI Responses and Chat Completions APIs, as well as 100+ other LLMs" (via any-llm / LiteLLM) | Handoffs, guardrails, tracing. Chat Completions mode against llama-server. |
| (a)/(e) prompt optimisation | stanfordnlp/dspy | Declarative LM programs plus optimisers | MIT | 3.5.0, 2026-11-10 | OpenAI-compatible endpoints (training knowledge) | Optimise router and verifier prompts offline. Not needed at runtime. |
| (b) agent loop | run-llama/llama_index | RAG plus agents | MIT | core 0.14.26, 2026-11-13 | OpenAILike / llama.cpp integrations (training knowledge) | RAG pieces if needed. Heavy. |
| (c) memory | letta-ai/letta → letta-ai/letta-code | Stateful agents with memory blocks. Old Python server archived; active work in TypeScript `letta-code`. | Apache-2.0 (both) | letta 0.34.12, 2026-10-12 | `letta backend local` option | Memory-block concept, git-tracked memory (MemFS), "sleeptime" consolidation pattern |
| (c) memory | mem0ai/mem0 | Extract, store and retrieve user facts. Library or self-hosted server. | Apache-2.0 | mem0ai 2.2.1, 2026-09-25 | LM Studio provider documented, with `json_schema` response_format | The fact-extraction and update (ADD/UPDATE/DELETE) prompt pattern. The library form is enough. |
| (c) memory | getzep/graphiti | Temporal knowledge graph | Apache-2.0 | graphiti-core 0.32.1, 2026-11-24 | Needs a graph DB (training knowledge) | Bi-temporal "fact valid from/to" idea for corrections |
| (c) memory | topoteretes/cognee | Memory/knowledge-graph pipeline | Apache-2.0 | 1.6.11, 2026-11-26 | Not verified | Probably too heavy |
| (b)(c)(d)(h) full agent | NousResearch/hermes-agent | Self-improving agent: creates and edits skills, has memory, FTS5 session search, MCP, native Windows | MIT | 0.19.0, 2026-07-20 (PyPI; repo may be newer) | "Your own endpoint" works | Best reference design for a skills and memory learning loop |
| (f)(h) coding agent | All-Hands-AI/OpenHands | Autonomous coding agent in sandboxed runtimes | MIT (root LICENSE) | openhands-ai 1.11.0, 2026-07-09 | Via LiteLLM (training knowledge) | Sandbox and runtime design for self-editing. Heavy (Docker). |
| (d)(g) full agent | block/goose | General agent with desktop and CLI (Windows too), MCP-native, Agent Skills, in-process local models | Apache-2.0 | n/a (Rust) | "Load local models directly inside goose, without a separate model server" | Skills-loading UX, MCP extension model. Rust, so a reference rather than a dependency. |
| (g) MCP | modelcontextprotocol/python-sdk | Official MCP client and server | MIT | mcp 2.3.0, 2026-10-02 | n/a | Use directly as the MCP client |
| (a) router | aurelio-labs/semantic-router | Embedding-based intent routing | MIT | 1.3.1, 2026-11-27 | Fully local with FastEmbed (`bge-small-en-v1.5`), no API keys | Use directly for skill and tool routing |
| (a) router | lm-sys/RouteLLM | Strong-vs-weak model cost router | Apache-2.0 | 0.2.0, 2024-07-08 (dormant) | Trained routers | Idea only. Stale. |
| (f) test-fix | Aider-AI/aider | Coding agent with lint and test auto-fix loop | Apache-2.0 | aider-chat 0.86.2, 2026-02-12 | Python <3.13 | The `--test-cmd` / `--auto-test` loop pattern |
| (d) spec | agentskills/agentskills | The open Agent Skills spec | Apache-2.0 code, CC-BY-4.0 docs | n/a | n/a | Spec to implement |
| backend | ggml-org/llama.cpp | llama-server | MIT | n/a | n/a | Tool calling, grammar, MCP (stdio) |

Sources: licences — [langgraph](https://raw.githubusercontent.com/langchain-ai/langgraph/HEAD/LICENSE), [llama_index](https://raw.githubusercontent.com/run-llama/llama_index/HEAD/LICENSE), [smolagents](https://raw.githubusercontent.com/huggingface/smolagents/HEAD/LICENSE), [pydantic-ai](https://raw.githubusercontent.com/pydantic/pydantic-ai/HEAD/LICENSE), [agno](https://raw.githubusercontent.com/agno-agi/agno/HEAD/LICENSE), [openai-agents-python](https://raw.githubusercontent.com/openai/openai-agents-python/HEAD/LICENSE), [dspy](https://raw.githubusercontent.com/stanfordnlp/dspy/HEAD/LICENSE), [letta](https://raw.githubusercontent.com/letta-ai/letta/HEAD/LICENSE), [letta-code](https://raw.githubusercontent.com/letta-ai/letta-code/HEAD/LICENSE), [mem0](https://raw.githubusercontent.com/mem0ai/mem0/HEAD/LICENSE), [graphiti](https://raw.githubusercontent.com/getzep/graphiti/HEAD/LICENSE), [cognee](https://raw.githubusercontent.com/topoteretes/cognee/HEAD/LICENSE), [hermes-agent](https://raw.githubusercontent.com/NousResearch/hermes-agent/HEAD/LICENSE), [OpenHands](https://raw.githubusercontent.com/All-Hands-AI/OpenHands/HEAD/LICENSE), [goose](https://raw.githubusercontent.com/block/goose/HEAD/LICENSE), [MCP python-sdk](https://raw.githubusercontent.com/modelcontextprotocol/python-sdk/HEAD/LICENSE), [RouteLLM](https://raw.githubusercontent.com/lm-sys/RouteLLM/HEAD/LICENSE), [semantic-router](https://raw.githubusercontent.com/aurelio-labs/semantic-router/HEAD/LICENSE), [aider](https://raw.githubusercontent.com/Aider-AI/aider/HEAD/LICENSE.txt), [agentskills](https://raw.githubusercontent.com/agentskills/agentskills/HEAD/LICENSE), [llama.cpp](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/LICENSE). Versions and dates come from the PyPI JSON API, e.g. [pypi.org/project/pydantic-ai](https://pypi.org/project/pydantic-ai/), [pypi.org/project/routellm](https://pypi.org/project/routellm/).

**Supporting details by sub-area**
- (a) Routing: semantic-router's quickstart "runs entirely on your machine, with a small local embedding model and no API keys" using `semantic-router[fastembed]` and `FastEmbedEncoder(name="BAAI/bge-small-en-v1.5")`. It also supports hybrid sparse+dense matching — [semantic-router README](https://github.com/aurelio-labs/semantic-router)
- (a) RouteLLM's last PyPI release was 0.2.0 on 2024-07-08, so it is effectively unmaintained — [PyPI routellm](https://pypi.org/project/routellm/)
- (b) The OpenAI Agents SDK says it is "provider-agnostic, supporting the OpenAI Responses and Chat Completions APIs, as well as 100+ other LLMs", with any-llm and LiteLLM integrations — [openai-agents-python README](https://github.com/openai/openai-agents-python)
- (b) smolagents' README has a "Local models served by Llama App (llama.cpp)" section and supports MCP tools via `ToolCollection.from_mcp`. It warns that "The built-in `LocalPythonExecutor` is **not a security sandbox**" — [smolagents README](https://github.com/huggingface/smolagents)
- (b) Pydantic AI covers "virtually every model and provider (... Ollama, and dozens more)" and ships a built-in `'test'` model for unit testing with no API key — [pydantic-ai README](https://github.com/pydantic/pydantic-ai)
- (c) Letta: "The current source code lives in letta-ai/letta-code". The old V1 Python server is on an `archive` branch. Letta Code tracks all context, memory blocks included, "via git" (MemFS) and offers "periodic dreaming with /sleeptime" and viewing memory with `/palace` — [letta README](https://github.com/letta-ai/letta), [letta-code README](https://github.com/letta-ai/letta-code)
- (c) mem0 runs as a library, a self-hosted server or a cloud service. The self-hosted server uses docker compose and has auth on by default. The LM Studio provider config passes `lmstudio_base_url` and a `json_schema` response_format — [mem0 README](https://github.com/mem0ai/mem0), [mem0 LM Studio docs](https://raw.githubusercontent.com/mem0ai/mem0/HEAD/docs/components/llms/models/lmstudio.mdx). Note: the sample config still sets `OPENAI_API_KEY` "used for embedding model", so a local embedder must be configured explicitly to stay fully offline.
- (c)(h) Hermes Agent: "Agent-curated memory with periodic nudges. Autonomous skill creation after complex tasks. Skills self-improve during use. FTS5 session search with LLM summarization", plus Honcho user modelling. It has native Windows support (PowerShell) and six terminal backends (local, Docker, SSH, Modal, Daytona, Vercel Sandbox) — [hermes-agent README](https://github.com/NousResearch/hermes-agent)
- (f) Aider fixes lint and test failures automatically "using the `--test-cmd <test-command>` and `--auto-test` switch" — [aider lint-test docs](https://raw.githubusercontent.com/Aider-AI/aider/HEAD/aider/website/docs/usage/lint-test.md)
- (g) MCP: goose is MCP-native, with a desktop app on macOS, Linux and Windows — [goose README](https://github.com/block/goose). llama-server itself can now expose tools from MCP servers. Only the stdio transport is supported (PR #26062) — [llama.cpp server README](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/tools/server/README.md)
- (h) Agno advertises an `/improve` skill: "Keep useful changes and regression tests so each round builds on the last ... scheduled improvement runs in a sandbox that return pull requests for review" — [agno README](https://github.com/agno-agi/agno)
- (h) Letta Code agents "learn and evolve ... through rewriting their own memory, skills, prompts, and even the harness itself (through mods)" — [letta-code README](https://github.com/letta-ai/letta-code)

### Inferences
- Minimal low-dependency stack recommendation (Python sidecar):
  1. **Transport:** the plain `openai` Python client pointed at llama-server (`/v1/chat/completions`).
  2. **Agent loop:** Pydantic AI, because it is MIT, typed, has structured output and a TestModel for code-decided testing, and is very active. It also has an official SKILL.md path through `pydantic-ai-harness`. Fallback: a hand-written loop of about 150 lines, modelled on smolagents' ToolCallingAgent (Apache-2.0, attribute it).
  3. **Router:** semantic-router with FastEmbed (local, MIT) for skill and intent routing. Add a small rule table in code for model choice: Arabic goes to Jais, coding goes to a Qwen coder, and so on. Don't use RouteLLM.
  4. **Memory:** a home-made SQLite store (facts, preferences, corrections as few-shot examples) with FTS5 plus embeddings. It is viewable and editable as plain rows or Markdown files. Borrow mem0's extract/update prompt pattern and Letta's memory-block and git-tracked idea. Avoid graph DBs (Graphiti, Cognee) at first.
  5. **Skills:** implement the agentskills.io progressive disclosure directly (a scanner plus a `load_skill` tool), or use the pydantic-ai-harness `Skills` capability.
  6. **MCP:** the official `mcp` Python SDK (MIT).
  7. **Self-improvement:** follow the Aider test-cmd loop plus Agno's "PR for review" pattern, applied in a git worktree. Hermes Agent and Letta Code are design references, not dependencies.
- LangGraph, LlamaIndex, Agno, OpenHands and Cognee all work but bring large dependency trees, which is a poor fit for a small Windows sidecar installer.

### Gaps
- Activity numbers (stars, commit counts) could not be read because api.github.com was blocked. Activity was judged only from PyPI release dates.
- No live check was done on DSPy, LlamaIndex or Graphiti local-endpoint docs. Those are noted as training knowledge.
- Zep (getzep/zep) as a product was not checked. Only Graphiti, which is Apache-2.0, was. Zep's community edition status is unverified.
- Hermes Agent's PyPI release (2026-07-20) may lag its GitHub repo. Not verified.

## Q2. Which support Claude-style SKILL.md skills natively?

### Takeaway
Native SKILL.md / agentskills.io support was confirmed in: OpenAI Agents SDK (sandbox harness), Pydantic AI (through the separate `pydantic-ai-harness` package), goose, Hermes Agent and Letta Code. Agno and the older Pydantic route rely on third-party adapters. No evidence was found for smolagents, LangGraph or LlamaIndex. The spec is small enough to implement directly.

### Cited Findings
- The spec: a skill is a folder with a `SKILL.md` holding at minimum `name` and `description`, plus optional `scripts/`, `references/` and `assets/`. Loading uses progressive disclosure: (1) discovery loads only name and description at startup, (2) activation reads the full SKILL.md, (3) execution runs bundled code or loads files as needed. Code is Apache-2.0 and docs are CC-BY-4.0. Format "originally developed by Anthropic, released as an open standard" — [agentskills/agentskills README](https://github.com/agentskills/agentskills)
- Anthropic's example skills, including docx, pdf, pptx and xlsx, are Apache-2.0 — [anthropics/skills README](https://github.com/anthropics/skills)
- Spec frontmatter limits: `name` max 64 chars, `description` max 1,024 chars (secondary source) — [dev.to article](https://dev.to/nathanielc85523/skillmd-goes-multi-ecosystem-how-the-agent-skills-standard-jumped-from-anthropic-to-openai-and-3oeg)
- OpenAI Agents SDK: the harness scans configured directories for SKILL.md and adds each skill's name and description to context. Frontmatter follows the Agent Skills spec. Launched with the sandbox harness on 15 Apr 2026, Python first — [OpenAI tools-skills guide](https://developers.openai.com/api/docs/guides/tools-skills?site_locale=en), [OpenAI: next evolution of the Agents SDK](https://openai.com/index/the-next-evolution-of-the-agents-sdk/)
- Pydantic AI: the `pydantic-ai-harness` package has a `Skills` capability that takes skill directories. The model sees name and description and loads the body via a `load_capability` tool, with include/exclude filters — [Pydantic AI harness skills docs](https://pydantic.dev/docs/ai/harness/skills/). A third-party package describes the harness reader as minimal (it does not read or execute bundled files) and adds resource and script tools — [pydantic-ai-skills on PyPI](https://pypi.org/project/pydantic-ai-skills/)
- goose: built-in Skills extension, enabled by default. It adds discovered skill names and descriptions to instructions and loads the full skill when a request matches. Also offers `goose skills list` and `/skills` — [goose using-skills docs](https://raw.githubusercontent.com/block/goose/HEAD/documentation/docs/guides/context-engineering/using-skills.md)
- Hermes Agent: skills "compatible with the agentskills.io open standard", live in `~/.hermes/skills/` with external directories supported. "The agent can modify or delete any skill" — [Hermes skills docs](https://raw.githubusercontent.com/NousResearch/hermes-agent/HEAD/website/docs/user-guide/features/skills.md)
- Letta Code loads global (`~/.letta`), project (`.agents/skills`) and agent-scoped skills — [letta-code README](https://github.com/letta-ai/letta-code)
- Agno: SKILL.md support via the third-party `agent-skills-sdk` adapter, not an official feature (search summary) — [agent-skills-sdk on PyPI](https://pypi.org/project/agent-skills-sdk/)

### Inferences
- For the Super App, the simplest path is a home-made loader of about 100 lines: scan folders, parse YAML frontmatter, put name and description in the system prompt, expose a `load_skill(name)` tool, and let the semantic-router pre-select the top-k skills. This keeps exact compatibility with Claude skills, and the anthropics/skills Apache-2.0 skills can be reused with attribution.

### Gaps
- agentskills.io (the spec page and client showcase) could not be fetched because of a network block. Exact optional frontmatter fields (e.g. `license`, `allowed-tools`, `metadata`) were not verified live.
- No evidence was found either way for smolagents, LangGraph or LlamaIndex skills support.

## Q3. Which handle tool calling robustly with llama.cpp's server (grammar / JSON schema)?

### Takeaway
Robustness depends mostly on llama-server, not the framework. With Jinja templates (now on by default) llama-server parses tool calls natively for many families and falls back to a "Generic" handler for others. Gemma 4 got a dedicated parser (April 2026), but Qwen3.5 and Gemma 4 tool calling had known bugs during 2026. Any framework that speaks OpenAI Chat Completions works. The app should add its own validate-and-retry layer.

### Cited Findings
- llama-server's OpenAI-style function calling needs a tool-aware Jinja template. Native formats include Llama 3.x, Functionary, Hermes 2/3, Qwen 2.5, Mistral Nemo, Command R7B, DeepSeek R1 (WIP) and GPT-OSS. Unrecognised templates use a "Generic" handler ("may use more tokens"). Parallel tool calls are off by default (`"parallel_tool_calls": true`). Extreme KV-cache quantisation (e.g. `-ctk q4_0`) "can substantially degrade tool-calling performance" — [llama.cpp function-calling.md](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/docs/function-calling.md). Note: that doc's model table looks older than the current code.
- The current server README lists `--jinja` as default enabled, `--reasoning-format` (thoughts extracted into `reasoning_content`), `--grammar` / `--grammar-file` (BNF-like constraints), experimental built-in server tools (`--tools`, with `--tools-runtime docker:<image>`), and MCP stdio tools — [llama.cpp server README](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/tools/server/README.md)
- Gemma 4 support landed around build b8637 (PR #21309), and a "gemma 4 specialized parser" PR #21418 was merged — [llama.cpp PR #21309](https://github.com/ggml-org/llama.cpp/pull/21309), [PR #21418 overview](https://app.semanticdiff.com/gh/ggerganov/llama.cpp/pull/21418/overview)
- Reported problems: Qwen3.5 tool calls in XML form failing since llama.cpp 8255, and Qwen3 tool calls landing in `reasoning_content` when thinking is enabled — [llama.cpp issue #20809](https://github.com/ggml-org/llama.cpp/issues/20809), [issue #20837](https://github.com/ggml-org/llama.cpp/issues/20837). Gemma 4 tool calling was described as fragile across llama.cpp, Ollama and oobabooga — [HF forum](https://discuss.huggingface.co/t/gemma-4-bug-fixes-and-research-request/176979). Ollama v0.20.0 Gemma 4 tool calling was reported broken in Apr 2026 — [gist](https://gist.github.com/daniel-farina/87dc1c394b94e45bb700d27e9ea03193). These are community reports; current fix status is unverified.
- mem0's LM Studio config uses OpenAI-style `response_format: json_schema`, showing that local OpenAI-compatible servers are used for schema-constrained extraction — [mem0 LM Studio docs](https://raw.githubusercontent.com/mem0ai/mem0/HEAD/docs/components/llms/models/lmstudio.mdx)
- llama-server accepts `response_format` with `json_schema`, converted to a grammar (training knowledge, unverified in this session).

### Inferences
- Robust design: (1) pin a tested llama.cpp build per model. (2) Use native tool calling where the parser is native, e.g. Qwen and Gemma 4. (3) For models without good native tool templates (likely Jais), use a single `response_format: json_schema` "action" object instead of native tools, since grammar-constrained decoding makes the JSON valid. (4) Validate every call with Pydantic and retry once with the error. (5) Keep thinking/reasoning extraction on and check that tool calls are not lost in `reasoning_content`. (6) Avoid q4 KV cache for tool-using models.
- Framework choice barely matters for robustness: all the Python options call `/v1/chat/completions`. Pydantic AI's output validation and retries map well onto step (4).

### Gaps
- No source confirmed whether Jais has a tool-capable chat template or any llama.cpp tool parser. Treat Jais as "generic / JSON-schema mode only" until tested.
- The current llama.cpp tool-format list (e.g. Qwen3.x and Gemma 4 as native) was not verified from the live docs, which look stale.
- No head-to-head benchmark of framework tool-calling reliability on llama-server was found. The app should build its own generator-based test harness, as its CLAUDE.md requires.

## Q4. Self-check, planner+worker, test-and-fix and self-improving patterns: what to reuse

### Takeaway
None of these needs a framework. They are short loops. Copy the Aider test-cmd loop, Agno's "improve in sandbox, return a PR" pattern and the skill-learning loops in Hermes and Letta. Put sandboxing and rollback in code: git worktree, tests, then merge or reset.

### Cited Findings
- Aider: `--test-cmd` plus `--auto-test` makes it run tests after edits and fix the failures — [aider lint-test docs](https://raw.githubusercontent.com/Aider-AI/aider/HEAD/aider/website/docs/usage/lint-test.md)
- Agno: improvement runs "in a sandbox that return pull requests for review", keeping "useful changes and regression tests" — [agno README](https://github.com/agno-agi/agno)
- Hermes: autonomous skill creation and self-improving skills — [hermes-agent README](https://github.com/NousResearch/hermes-agent)
- Letta Code: memory and skills tracked in git (MemFS) and rewritten by the agent — [letta-code README](https://github.com/letta-ai/letta-code)
- smolagents warns that its local Python executor is not a security boundary. Use Docker or a remote sandbox instead — [smolagents README](https://github.com/huggingface/smolagents)
- OpenHands (MIT) runs coding agents in sandboxed runtimes — [OpenHands LICENSE](https://raw.githubusercontent.com/All-Hands-AI/OpenHands/HEAD/LICENSE) (runtime detail is training knowledge)

### Inferences
- Self-check / second opinion: run a verifier prompt on a different local model with a JSON-schema verdict (`ok`, `issues[]`). Exact things (money, dates, measurements) are re-computed in code, never judged by a model.
- Planner+worker: the planner emits a JSON-schema plan (list of steps with skill and tool). A worker loop runs each step. Use Pydantic AI agents or a hand-rolled loop.
- Self-improving app: the agent edits code only in a `git worktree` on a branch. Run pytest and the generator tests. Merge only if they pass and Ali approves (the "ask before risky actions" rule), otherwise `git worktree remove`. On Windows, Docker may not be available, so a separate worktree plus a restricted subprocess is the realistic minimum.

### Gaps
- No Windows-native lightweight sandbox was evaluated, e.g. Windows Sandbox or AppContainer. Needs separate research.
