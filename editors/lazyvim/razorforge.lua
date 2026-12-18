-- Copy to ~/.config/nvim/lua/plugins/razorforge.lua. LazyVim owns format-on-save.
return {
  "stevearc/conform.nvim",
  opts = function(_, opts)
    opts.formatters = opts.formatters or {}
    opts.formatters.razorforge = {
      command = "razorforge",
      args = { "--stdin-filepath", "$FILENAME" },
      stdin = true,
    }
    opts.formatters_by_ft = opts.formatters_by_ft or {}
    local types = vim.split(
      "cs razor cshtml xml xaml html css scss javascript javascriptreact typescript typescriptreact json jsonc",
      " "
    )
    table.insert(types, "") -- Some MSBuild suffixes have no Neovim filetype.
    local supported = vim.split(
      "cs csx razor cshtml xml csproj props targets fsproj vbproj slnx proj resx nuspec runsettings pubxml config xaml axaml html htm js mjs cjs jsx ts mts cts tsx json jsonc css scss",
      " "
    )
    for _, ft in ipairs(types) do
      local previous = opts.formatters_by_ft[ft]
      opts.formatters_by_ft[ft] = function(buf)
        local ext = vim.fn.fnamemodify(vim.api.nvim_buf_get_name(buf), ":e")
        if vim.tbl_contains(supported, ext:lower()) then
          return { "razorforge", lsp_format = "never" }
        end
        if type(previous) == "function" then
          return previous(buf)
        end
        return previous or {}
      end
    end
  end,
}
