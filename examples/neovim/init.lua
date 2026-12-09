vim.g.mapleader = ' '
vim.opt.number = true
vim.opt.relativenumber = true
vim.opt.cursorline = true
vim.opt.termguicolors = true
vim.opt.signcolumn = 'yes'
vim.opt.splitbelow = true
vim.opt.splitright = true
vim.opt.scrolloff = 4
vim.opt.ignorecase = true
vim.opt.smartcase = true
vim.opt.autoindent = true
vim.opt.expandtab = true
vim.opt.shiftwidth = 4
vim.opt.softtabstop = -1
vim.opt.tabstop = 4
vim.opt.undofile = true
vim.opt.autocomplete = true
vim.opt.autocompletedelay = 120
vim.opt.completeopt = { 'menuone', 'noselect', 'popup' }
vim.opt.laststatus = 3
vim.opt.statusline = ' %<%f %m%r%=%y  %l:%c  %p%% '
if vim.env.WAYLAND_DISPLAY and vim.fn.executable('wl-copy') == 1
    and vim.fn.executable('wl-paste') == 1 then
  vim.opt.clipboard = 'unnamedplus'
end
vim.cmd.syntax('enable')
vim.cmd.colorscheme('retrobox')

vim.pack.add({
  { src = 'https://github.com/nvim-treesitter/nvim-treesitter', version = 'a7250f678e38943f12cd72c6d962ad564626c0aa' },
  { src = 'https://github.com/nvim-mini/mini.pick', version = 'da1e0a2ffc88e25a69261624668f11b48268146b' },
  { src = 'https://github.com/lewis6991/gitsigns.nvim', version = 'c932f605baf74156ecfd2f6de4e498cdb815e310' },
}, { confirm = false })

require('mini.pick').setup()
require('gitsigns').setup()
local languages = { 'c', 'cpp', 'rust', 'lua', 'python' }
vim.api.nvim_create_user_command('InstallParsers', function()
  require('nvim-treesitter').install(languages):wait(300000)
end, { desc = 'Install Tree-sitter parsers for the configured languages' })
vim.api.nvim_create_autocmd('FileType', {
  pattern = languages,
  callback = function(event)
    if pcall(vim.treesitter.start, event.buf) then
      vim.bo[event.buf].indentexpr = "v:lua.require'nvim-treesitter'.indentexpr()"
    end
  end,
})

local servers = {
  clangd = {
    cmd = { 'clangd' }, filetypes = { 'c', 'cpp' },
    root_markers = { { 'compile_commands.json', 'compile_flags.txt', '.clangd' }, '.git' },
  },
  rust_analyzer = {
    cmd = { 'rust-analyzer' }, filetypes = { 'rust' }, root_markers = { 'Cargo.toml', '.git' },
  },
  lua_ls = {
    cmd = { 'lua-language-server' }, filetypes = { 'lua' }, root_markers = { '.luarc.json', '.git' },
    settings = { Lua = { telemetry = { enable = false } } },
  },
  pyright = {
    cmd = { 'pyright-langserver', '--stdio' }, filetypes = { 'python' },
    root_markers = { { 'pyrightconfig.json', 'pyproject.toml', 'setup.py' }, '.git' },
  },
}
for name, config in pairs(servers) do
  vim.lsp.config(name, config)
  if vim.fn.executable(config.cmd[1]) == 1 then vim.lsp.enable(name) end
end
vim.api.nvim_create_autocmd('LspAttach', {
  callback = function(event)
    local client = vim.lsp.get_client_by_id(event.data.client_id)
    if client and client:supports_method('textDocument/completion', event.buf) then
      vim.opt_local.complete:prepend({ 'o' })
    end
    vim.keymap.set('n', 'gd', vim.lsp.buf.definition, { buffer = event.buf, desc = 'Definition' })
  end,
})
vim.diagnostic.config({ virtual_text = true, severity_sort = true, signs = true, underline = true })

local map = vim.keymap.set
map('n', '<leader>ff', '<cmd>Pick files<cr>', { desc = 'Find files' })
map('n', '<leader>fg', '<cmd>Pick grep_live<cr>', { desc = 'Search project text' })
map('n', '<leader>fb', '<cmd>Pick buffers<cr>', { desc = 'Find buffer' })
map('n', '<leader>e', vim.diagnostic.open_float, { desc = 'Show diagnostic' })
map('n', '<leader>hp', '<cmd>Gitsigns preview_hunk<cr>', { desc = 'Preview Git hunk' })
map('n', '[b', '<cmd>bprevious<cr>', { desc = 'Previous buffer' })
map('n', ']b', '<cmd>bnext<cr>', { desc = 'Next buffer' })
for _, direction in ipairs({ 'h', 'j', 'k', 'l' }) do
  map('n', '<C-' .. direction .. '>', '<C-w>' .. direction, { desc = 'Focus split' })
end

vim.cmd.packadd('chroma')
require('chroma').setup()
