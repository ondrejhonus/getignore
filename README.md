# getignore | get .gitignore
A CLI app made in Rust, that pulls a .gitignore from "https://www.toptal.com/developers/gitignore/api/{enviroment}"

# Installation
If you're new to rust, install rust and make sure ~/.cargo/bin is in your PATH (add this to ~/.bashrc or ~/.zshrc etc.)
```
export PATH=$PATH:~/.cargo/bin/
```

Then with rust installed, run this to install `getignore`
```
# clone this repository
git clone https://github.com/ondrejhonus/getignore
cd getignore

# install with cargo
cargo install --path .
```

# Usage
To add a gitignore template to your existing .gitignore (or create it) use:
```
getignore <enviroment>
```
> eg. `getignore rust`

To overwrite your existing gitignore, use:
```
getignore --clear <enviroment>
```
> You can also use `-c` for short
