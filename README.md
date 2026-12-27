# Stars
3d world with stars and comets in your terminal!

The name is not very creative, but does it really need to be?
## Purpose
If you know something about linux, you shouldve heard about kitty - a terminal emulator. 

If you dug more into that topic you also might've heard about kittens - terminal programs and extensions. One of those, called `panel` draws your wallpaper(and much more actually) from terminal programs. You can put btop, fetch and any other thing actually. Hovewer at one point youll probably want to put something completely useless, but interesting and dynamic so you can stare at it and not get bored. It was like that for me aswell and i thought that having stars as my wallpaper will be really nice :3
### Anyway...
...here's how it looks on it's own: ![stars](image.png)
Pretty much everything is configurable and can be passed as argument to command, so there's a lot of freedom.
## Usage
1. Download the latest binary from releases:
   ```sh
   curl -LO https://github.com/FishyNavi/stars/releases/download/v1.0.0/stars
   ```
2. Make executable and run:
   ```sh
   chmod +x stars && ./stars
   ```
That's it.

You can view all available configuration flags by running `./stars --help`.

## Build
1. Clone the repo:
   ```sh
   git clone github.com/FishyNavi/stars
   ```
2. Navigate into it:
   ```sh
   cd stars
   ```
3. Build:
   ```sh
   cargo build --release
   ```
