<div align="center">
  <a href="README.md"><img src="assets/logo.svg" alt="Bevelry" height="44"></a>
</div>

# Security Policy

## Supported versions

Fixes go to the latest version on the default branch.
Older versions are not maintained.

## Reporting a vulnerability

Report security problems privately, and not through a public issue.

- Preferred: open a private security advisory with the "Report a vulnerability"
  button on the Security tab of this repository.
- Alternative: email the maintainer at stivenagostingjekaj@gmail.com.

Include the steps to reproduce, the version of Slint, and the impact as you
understand it.
You can expect a first answer within a few days.

## The threat model

Bevelry is a set of `.slint` files and a small Rust crate that gives their
path. It opens no network connection. It reads no file while an application
runs. It has no `unsafe` code.

**The text in a widget is untrusted.**
An application shows text from other people in a list or a field.

**These are in scope:**

- A text, a number, or a list of rows that makes a widget panic or hang.
- A widget that shows a text in a place where the application did not put it.
- A file in the crate that is not necessary for the library.

**These are out of scope:**

- Faults in Slint itself. Report those to
  [Slint](https://github.com/slint-ui/slint/security).
- What an application does with a text that a widget gives it.
