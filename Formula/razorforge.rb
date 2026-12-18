class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.3"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.3/razorforge-0.1.3-linux-x64.tar.gz"
    sha256 "1c92739a60411af6860a46851d9beecbee64f0f82f8607de51e420043dcfedea"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.3.tar.gz"
    sha256 "5198bafc0651974f11449774082f07967c87544137facf05cd6b57425a7ad6f5"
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
