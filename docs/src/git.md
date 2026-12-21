# Git and GitHub

> Put a folder under version control, on your computer or on GitHub, without leaving the editor.

## Set up version control

Open a folder that is not a git repository and the git panel offers two buttons: **Initialize Repository** (a plain `git init`) and **Set up and publish…**. The second one makes the folder a repository with a first commit, then asks where it should live:

- **Private on GitHub**
- **Public on GitHub**
- **Only on this computer**

Choosing the computer needs no GitHub account. You can also run **github: publish** from the command palette, and a push in a folder with no remote opens the same question.

> If the first commit fails, git does not know who you are yet. Signing in to GitHub fills this in for you, or run **git: set identity** (see below).

## Sign in to GitHub

To push or pull over HTTPS, run **github: sign in** from the command palette.

1. A window shows your one-time code in large type. The code is already copied to your clipboard. The same code stays in a message at the bottom of the editor until you finish.
2. Press **Copy code and open GitHub**. On the GitHub page, type or paste the code, press **Continue**, then **Authorize**. (If GitHub shows empty boxes and asks for a code, it is the code from the window.)
3. Go back to semi-colon. It notices the approval by itself and says who you are signed in as.
4. The token stays in your own system keychain, so each person pushes to their own GitHub account. If git has no name and email yet, they are taken from your GitHub account.

The token answers git's github.com password prompts. If you push or publish without signing in, the sign-in starts by itself. **github: sign out** removes it.

SSH remotes, and any git credentials you already have, are not affected: they keep working as before.

## Everything else, without the terminal

These are in the git panel's **…** menu and in the command palette. The rest of git (stage, unstage, commit, amend, push, pull, fetch, branches, stash, tags, history, conflicts) is in the git panel itself.

- **Merge Branch…** picks a branch and merges it into the one you are on. If the two changed the same lines, semi-colon lists the files with conflicts. Open each one, choose which side to keep, stage it, and commit from the git panel.
- **Abort Merge** gives up a merge and puts the branch back as it was.
- **Undo a Commit (Revert)…** lists your latest commits; the one you pick is undone by a new commit that reverses it, so the history is kept. **Abort Revert** gives up if it stopped on conflicts.
- **Rebase onto Branch…** replays your commits on top of another branch. If it stops on conflicts, resolve and stage the files, then run **Continue Rebase**; **Abort Rebase** puts everything back. Rebasing rewrites your commits, so a branch you already pushed needs a force push afterwards.
- **Delete Tag…** removes a tag on your computer, or on GitHub too.
- **Set Name and Email for Commits…** sets who your commits are from, as `Your Name <you@example.com>`.
- **Clone**, from the git panel, also works for your private GitHub repositories once you are signed in.

## Commands

| Command | What it does |
|---|---|
| `github: sign in` | Starts the GitHub sign-in |
| `github: sign out` | Removes the saved sign-in |
| `github: publish` | Sets up version control: first commit, then your computer or GitHub |
| `git: merge branch` | Merges a branch into the current one |
| `git: abort merge` | Cancels a merge that stopped on conflicts |
| `git: revert commit` | Undoes a commit with a new commit |
| `git: abort revert` | Cancels a revert that stopped on conflicts |
| `git: rebase branch` | Rebases the current branch onto another |
| `git: continue rebase` | Carries on after you resolved conflicts |
| `git: abort rebase` | Cancels a rebase and restores the branch |
| `git: delete tag` | Deletes a tag here, or here and on GitHub |
| `git: set identity` | Sets the name and email on your commits |
