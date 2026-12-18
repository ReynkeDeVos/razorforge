class Razorforge < Formula
  desc "Opinionated formatter for C#, Razor, MSBuild and web files"
  homepage "https://github.com/ReynkeDeVos/razorforge"
  version "0.1.6"

  if OS.linux? && Hardware::CPU.intel?
    url "https://github.com/ReynkeDeVos/razorforge/releases/download/v0.1.6/razorforge-0.1.6-linux-x64.tar.gz"
    sha256 "cce66087f5a3b6b5a80e6b7bbe71f9afaa9032ff7efd1280703697784e5e127c"
  else
    url "https://github.com/ReynkeDeVos/razorforge/archive/refs/tags/v0.1.6.tar.gz"
    sha256 "2ff60d4d8deb7d960a36c2182d10b4fdfaecc9c059d45b47778aa31c14528cc7"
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
