## Context
Building an MCP server that bridges AI assistants with macOS system commands requires careful consideration of security, performance, and compatibility. The server must support multiple AI clients (Claude Code, Codex, Factory Droid) while providing a secure execution environment for system operations.

## Goals / Non-Goals
- Goals:
  - Secure command execution with proper authorization
  - Multi-client support (Claude Code primary, others secondary)
  - Comprehensive audit logging and monitoring
  - Performance optimized for real-time AI interactions
  - MCP protocol compliance
- Non-Goals:
  - Windows/Linux support (macOS focus only)
  - Graphical user interface
  - Complex workflow orchestration (keep it simple)

## Decisions
- **Decision**: Use Rust for memory safety and performance
  - **Rationale**: Prevents common vulnerabilities, excellent async support, strong type system
  - **Alternatives considered**: Go (simpler but less performant), Python (slow for system operations)

- **Decision**: Implement layered security architecture
  - **Rationale**: Command validation → Authorization → Execution → Audit pipeline
  - **Alternatives considered**: Single validation layer (insufficient security)

- **Decision**: Use Tokio async runtime
  - **Rationale**: Best-in-class async support, excellent ecosystem, mature
  - **Alternatives considered**: async-std (less mature), sync approach (poor performance)

## Risks / Trade-offs
- **Security Risk**: Command injection attacks → Mitigation: strict input validation and whitelisting
- **Performance Risk**: Blocking operations → Mitigation: async execution with timeouts
- **Compatibility Risk**: MCP spec changes → Mitigation: version negotiation and backwards compatibility
- **Complexity Trade-off**: Security vs usability → Prioritize security, add convenience features later

## Migration Plan
1. Phase 1: Core MCP server with basic command execution
2. Phase 2: Security layer and authorization
3. Phase 3: Multi-client support and advanced features
4. Phase 4: Performance optimization and monitoring

## Open Questions
- Which specific macOS commands should be whitelisted by default?
- Should we support custom command registration?
- How to handle long-running operations (notifications, progress updates)?
- What level of user interaction for authorization prompts?