# Changelog

## 0.2.0

- CSV output is quoted, holds the whole text (it was cut at 80 characters) and has no blank lines.
- CSV refuses content it cannot hold, instead of writing a placeholder.
- `StdioPort::send` returns an error instead of panicking when stdout is closed.
- `register` and `register_with_config` return the port they replace.
