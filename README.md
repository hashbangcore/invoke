# Invoke

A command-line tool for managing and executing scripts with ease.

## Features

- **Script Management**: Create, edit, and list scripts
- **Execution**: Run scripts with arguments
- **Shell Completion**: Generate completion scripts for various shells

## Installation

```sh
cargo install invoke
```

## Usage

### Basic Commands

```sh
# List available scripts
invoke list

# Display script contents
invoke show <script-name>

# Edit a script (uses $EDITOR or $VISUAL)
invoke edit <script-name>

# Execute a script
invoke script <script-name> [args...]

# Remove a script
invoke remove <script-name> 

# Move a script
invoke move <script-path> <new-script-path>

# Generate shell completion
invoke completion <shell>
```

### Example Workflow

1. Create a new script:
   ```sh
   invoke edit demo
   ```

2. Edit the script (opens in your default editor):
   ```sh
   #!/bin/sh
   echo "Hello, $1!"
   ```

3. Run the script:
   ```sh
   invoke script demo "World"
   ```

4. Remove the script:
   ```sh
   invoke remove demo
   ```

## Environment Variables

Invoke uses the following environment variables:

- `INVOKE_STORE` - Path to the directory where scripts are stored. Fallbacks `XDG_CONFIG_HOME` or `~/.config/invoke`.
- `EDITOR` - Editor to use when editing scripts. Fallback `VISUAL`.

## Shell Completion

Generate completion scripts for your shell:

```sh
# For bash
invoke completion bash > /path/to/completion/invoke

# For zsh
invoke completion zsh > /path/to/completion/_invoke

# For fish
invoke completion fish > /path/to/completion/invoke.fish
```

## License

BSD-2-Clause
