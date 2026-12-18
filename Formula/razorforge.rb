class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.1"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.1/razorforge-0.1.1-linux-x64.tar.gz"
    sha256 "421323dcf4132fbdf2668a3c0afc871fb8cec44da8466a6756ed97ebce3a82a0"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.1.tar.gz"
    sha256 "6c3caa23ecf79e27acbb4724397ad0087c9aadf6760e90072fb4bf36511f29f3"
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
