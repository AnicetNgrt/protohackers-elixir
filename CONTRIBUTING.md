# Contributing to Protohackers Elixir

Thank you for your interest in contributing to this Protohackers Elixir implementation! This project follows along with Andrea Leopardi's video series solving network programming challenges.

## How to Contribute

### Reporting Issues

Found a bug or have a suggestion? Please open an issue with:
- Clear description of the problem
- Steps to reproduce (if applicable)
- Expected vs actual behavior
- Your environment (Elixir/Erlang versions)

### Pull Requests

1. **Fork and Clone**
   ```bash
   git clone https://github.com/your-username/protohackers-elixir.git
   cd protohackers-elixir
   ```

2. **Create a Feature Branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **Make Your Changes**
   - Follow existing code patterns in the codebase
   - Keep changes focused and atomic
   - Add tests for new functionality

4. **Code Quality**
   ```bash
   # Format your code
   mix format

   # Run tests
   mix test

   # Check for warnings
   mix compile --warnings-as-errors
   ```

5. **Commit Your Changes**
   ```bash
   git commit -m "feat: Add feature description"
   ```

   Use conventional commits:
   - `feat:` New feature
   - `fix:` Bug fix
   - `docs:` Documentation changes
   - `test:` Test additions/changes
   - `refactor:` Code refactoring
   - `perf:` Performance improvements

6. **Push and Create PR**
   ```bash
   git push origin feature/your-feature-name
   ```
   Then open a pull request with a clear description.

## Development Guidelines

### Code Style

- Run `mix format` before committing
- Follow Elixir community conventions
- Use meaningful variable and function names
- Add typespecs for public functions when appropriate

### Testing

- Write tests for new features
- Ensure all tests pass: `mix test`
- Aim for good test coverage
- Test edge cases and error conditions

### OTP Principles

- Follow OTP design patterns
- Use supervisors for fault tolerance
- Implement proper error handling ("let it crash" philosophy)
- Keep processes focused on a single responsibility

### Documentation

- Document public functions with `@doc`
- Add `@moduledoc` for new modules
- Update README.md if adding new challenges
- Include examples in documentation when helpful

## Project Structure

```
lib/protohackers/
├── application.ex          # OTP Application
├── echo_server.ex          # Problem 0
├── primer_server.ex        # Problem 1
├── prices_server/          # Problem 2
├── budget_chat_server.ex   # Problem 3
├── udp_server.ex          # Problem 4
└── mitm/                  # Problem 5
```

## Adding New Challenges

When implementing a new Protohackers challenge:

1. Create a new module in `lib/protohackers/`
2. Follow the existing server patterns
3. Add tests in `test/protohackers/`
4. Update the README.md challenges table
5. Ensure it integrates with the application supervisor

## Types of Contributions Welcome

- Bug fixes and improvements to existing solutions
- Performance optimizations
- Additional test coverage
- Documentation improvements
- Implementation of new Protohackers challenges
- Code refactoring for clarity

## Questions?

Feel free to open an issue for discussion or clarification on any aspect of the project.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.