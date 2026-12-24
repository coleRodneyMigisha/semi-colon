# Notebooks

> Open, edit and run `.ipynb` files.

## Running cells

Cells run on your computer, with the kernel the notebook names. `Shift+Enter` runs a cell and moves on; `Ctrl+Shift+Enter` runs them all.

A kernel runs code from the notebook's folder, so in a folder you have not trusted yet none is started until you do; the notebook still opens, and its saved outputs still show.

## Missing kernel packages

If the package needed to run cells is missing (`ipykernel` for Python, `IRkernel` for R), semi-colon asks before installing it: into the project's own virtual environment if it has one, otherwise a private one.

## Saving

Saving keeps text, tables and plots exactly as the kernel produced them.
