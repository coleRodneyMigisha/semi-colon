# LaTeX

> Edit `.tex` files with the PDF beside them, rebuilt when you save.

## Preview

In a `.tex` file press **▶** (or **Ctrl+Shift+V**, **⌘+Shift+V** on macOS). The PDF opens beside the source and is rebuilt each time you save; errors appear above it with their line. The preview shows the first 60 pages.

## Multi-file documents

Editing a chapter file previews the whole document: semi-colon finds the main file, or you can name it with `% !TEX root = ../main.tex` on the first line.

## Engines

Papers that use `fontspec` or system fonts are built with XeLaTeX (`% !TEX program = lualatex` or a `latexmkrc` overrides the choice).

A `latexmkrc` is a program, so it runs only once you have trusted the folder (the editor asks); until then the document is built without it.

## What you need

It uses your own LaTeX (`latexmk`, or `tectonic`) and poppler to draw the pages; see [Tools for running your code](tools-to-install).
