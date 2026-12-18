class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.5"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.5/razorforge-0.1.5-linux-x64.tar.gz"
    sha256 "796a8aba06f5900855a3616bfe1d334d2e71402e742c65b4e2e3d63d27c7c91e"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.5.tar.gz"
    sha256 "bf49e2a20f741410274872d18600ac2d23e8fefb19f3ed54a96629f3d94d2077"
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
