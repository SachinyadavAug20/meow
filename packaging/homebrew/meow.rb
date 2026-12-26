class Meow < Formula
  desc "Modal code editor with a six-crate pure-Rust + GPUI architecture, live tool-calling agent loop (Luna BYOK), inline diff approval, session persistence, and a pure-Rust 12-language LSP"
  homepage "https://github.com/SachinyadavAug20/Meow"
  version "0.1.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "3ceb5d4579d6c5ea8f7a92fb002192ff2268b8bb0ec8947e638b61908e48c0b5"
    else
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "62e7d965db8416392bf485ce91f8b7cb1ed9b106f3b19dc7fc088bf093bdb13f"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "<REPLACE_WITH_REAL_SHA256_ARM64_LINUX>"
    else
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "c73535b7aa8d85afb105683874391ba087c5dbb786cdbbd23d71fa4903446c5a"
    end
  end

  license "MIT"

  def install
    bin.install "meow"
  end

  test do
    system "#{bin}/meow", "--version"
  end
end
