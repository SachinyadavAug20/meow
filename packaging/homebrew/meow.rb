class Meow < Formula
  desc "Modal code editor with a six-crate pure-Rust + GPUI architecture, live tool-calling agent loop (Luna BYOK), inline diff approval, session persistence, and a pure-Rust 12-language LSP"
  homepage "https://github.com/SachinyadavAug20/Meow"
  version "0.1.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "<REPLACE_WITH_REAL_SHA256_ARM64>"
    else
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "<REPLACE_WITH_REAL_SHA256_X86_64_DARWIN>"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "<REPLACE_WITH_REAL_SHA256_ARM64_LINUX>"
    else
      url "https://github.com/SachinyadavAug20/Meow/releases/download/v0.1.0/meow-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "<REPLACE_WITH_REAL_SHA256_X86_64_LINUX>"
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
