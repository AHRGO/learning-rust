# Problem
Right now, I didn't have other option other to install rust via MINGW64 (git bash) on windows, but it didn't work at first.

Path problems, you know.

# Solution
First, I've checked if `cargo.exe` and `rustc.exe` have been installed after I've run the command from the docs:

```bash
ls -la ~/.cargo/bin
```

They were there. So, it was indeed a path problem.

Next, I've exported the path variable to the current shell:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

And then, I've executed `rustc --version`. It worked.

Finally, I've inputed the path on .bashrc:

```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
```
