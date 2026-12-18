class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.4"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.4/razorforge-0.1.4-linux-x64.tar.gz"
    sha256 "ba1e25ef494490f45594c584cd9c6824b2b33d2d02f57159f117e82a66a969a5"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.4.tar.gz"
    sha256 "e0e8f70da55a597d246977dcce2385c83bcbaecedacfbbfc9ce92f23b8873073"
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
