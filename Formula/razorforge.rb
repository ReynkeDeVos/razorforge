class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.0"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.0/razorforge-0.1.0-linux-x64.tar.gz"
    sha256 "9c73c408933cdf0736de905dfda80c484f2c58ed5a0caa7e7c597ae2f03f4fab"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.0.tar.gz"
    sha256 "741eb7321574686befe8591806f649b0174ad9d1f0a683c20bbc8b0ab878ed05"
    depends_on "rust" => :build
  end

  def install
    if File.file?("razorforge")
      bin.install "razorforge"
      doc.install "razorforge-NOTICES.txt"
    else
      system "cargo", "install", *std_cargo_args
    end
    bin.install "editors/helix/razorforge-helix"
  end

  test do
    assert_match "razorforge #{version}", shell_output("#{bin}/razorforge --version")
    assert_equal "class A\n{\n    int x;\n}\n", pipe_output("#{bin}/razorforge --stdin-filepath A.cs", "class A{int x;}", 0)
  end
end
