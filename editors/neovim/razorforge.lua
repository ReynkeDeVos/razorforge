-- Neovim 0.10+. Install in plugin/ for automatic formatting without a plugin manager.
local command = "razorforge"
local extensions = "cs csx razor cshtml xml csproj props targets slnx proj resx nuspec runsettings pubxml config ruleset dcproj html htm js mjs cjs ts mts cts slnf webmanifest json jsonc yaml yml css scss"

local function format(buf)
  if vim.bo[buf].buftype ~= "" or not vim.bo[buf].modifiable then return end
  local path = vim.api.nvim_buf_get_name(buf)
  if not vim.tbl_contains(vim.split(extensions, " "), vim.fn.fnamemodify(path, ":e"):lower()) then return end
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  local input = table.concat(lines, "\n") .. (vim.bo[buf].endofline and "\n" or "")
  local result = vim.system({ command, "--stdin-filepath", path }, { text = true, stdin = input }):wait(3000)
  if result.code ~= 0 or not result.stdout then
    vim.notify("RazorForge: " .. (result.stderr or "formatting failed"), vim.log.levels.WARN)
    return
  end
  local output = result.stdout:gsub("^\239\187\191", "")
  if output == input or (output == "" and input:find("%S")) then return end
  local view = vim.fn.winsaveview()
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, vim.split(output:gsub("\n$", ""), "\n"))
  vim.bo[buf].endofline = output:sub(-1) == "\n"
  vim.fn.winrestview(view)
end

vim.api.nvim_create_user_command("RazorForge", function() format(0) end, {})
vim.api.nvim_create_autocmd("BufWritePre", {
  group = vim.api.nvim_create_augroup("RazorForge", { clear = true }),
  callback = function(event) format(event.buf) end,
})
