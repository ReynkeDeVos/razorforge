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
      "cs razor cshtml xml html css scss javascript typescript json jsonc yaml yaml.docker-compose yaml.ghaction",
      " "
    )
    table.insert(types, "") -- Some MSBuild suffixes have no Neovim filetype.
    local supported = vim.split(
      "cs csx razor cshtml xml csproj props targets slnx proj resx nuspec runsettings pubxml config ruleset dcproj html htm js mjs cjs ts mts cts slnf webmanifest json jsonc yaml yml css scss",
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
