local supported = vim.split(
  "cs csx razor cshtml xml csproj props targets slnx proj resx nuspec runsettings pubxml config ruleset dcproj html htm js mjs cjs ts mts cts slnf webmanifest json jsonc yaml yml css scss",
  " "
)

require("conform").setup({
  formatters = {
    razorforge = {
      command = "razorforge",
      args = { "--stdin-filepath", "$FILENAME" },
      stdin = true,
    },
  },
  formatters_by_ft = {
    -- Some .NET extensions have no filetype, while XML covers unrelated files too.
    ["*"] = function(bufnr)
      local ext = vim.fn.fnamemodify(vim.api.nvim_buf_get_name(bufnr), ":e")
      return vim.tbl_contains(supported, ext:lower()) and { "razorforge" } or {}
    end,
  },
  format_on_save = { timeout_ms = 2000, lsp_format = "never" },
})
