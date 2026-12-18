class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.2"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.2/razorforge-0.1.2-linux-x64.tar.gz"
    sha256 "73227eb906e208de8f6758efc2dacef81af3e3056338323787f1fb467562c6a1"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.2.tar.gz"
    sha256 "4f6b0b4879d066aa24f187864024e58b15ac7db8562ed2b7212f4cfe8c23d858"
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
