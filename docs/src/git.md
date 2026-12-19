# Git and GitHub

> Put a folder under version control, on your computer or on GitHub, without leaving the editor.

## Set up version control

Open a folder that is not a git repository and the git panel offers two buttons: **Initialize Repository** (a plain `git init`) and **Set up and publish…**. The second one makes the folder a repository with a first commit, then asks where it should live:

- **Private on GitHub**
- **Public on GitHub**
- **Only on this computer**

Choosing the computer needs no GitHub account. You can also run **github: publish** from the command palette, and a push in a folder with no remote opens the same question.

> If the first commit fails, git does not know your name yet. Run `git config --global user.name "Your Name"` and `git config --global user.email you@example.com`, then try again.

## Sign in to GitHub

To push or pull over HTTPS, run **github: sign in** from the command palette.

1. semi-colon shows a one-time code (also copied to your clipboard) and opens github.com/login/device.
2. Enter the code and approve.
3. The token stays in your own system keychain, so each person pushes to their own GitHub account.

The token answers git's github.com password prompts. If you push or publish without signing in, the sign-in starts by itself. **github: sign out** removes it.

SSH remotes, and any git credentials you already have, are not affected: they keep working as before.

## Commands

| Command | What it does |
|---|---|
| `github: sign in` | Starts the GitHub sign-in |
| `github: sign out` | Removes the saved sign-in |
| `github: publish` | Sets up version control: first commit, then your computer or GitHub |
