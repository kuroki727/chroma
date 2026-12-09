local M = {}
local uv = vim.uv
local palette, previous
local watcher, timer, watched, path, group
local roles = vim.split(
  'background surface surfaceElevated surfaceHover foreground foregroundSecondary foregroundMuted '
    .. 'accent accentForeground border selection selectionForeground success warning error info', ' '
)

local function color(value)
  return type(value) == 'string' and value:match('^#%x%x%x%x%x%x$') ~= nil
end

local function read_palette()
  local fd, _, code = uv.fs_open(path, 'r', 0)
  if not fd then
    if code == 'ENOENT' then return false end
    return nil
  end
  local bytes = uv.fs_read(fd, 65537, 0)
  uv.fs_close(fd)
  if not bytes or #bytes > 65536 then return nil end
  local ok, value = pcall(vim.json.decode, bytes)
  if not ok or type(value) ~= 'table' or value.version ~= 1 then return nil end
  if value.enabled == false then return false end
  if value.enabled ~= true or type(value.colors) ~= 'table' or type(value.ansi) ~= 'table'
      or #value.ansi ~= 16 then return nil end
  for _, role in ipairs(roles) do
    if not color(value.colors[role]) then return nil end
  end
  for _, entry in ipairs(value.ansi) do
    if not color(entry) then return nil end
  end
  return value
end

local function remember()
  local terminal = {}
  for i = 0, 15 do terminal[i] = vim.g['terminal_color_' .. i] end
  previous = { name = vim.g.colors_name or 'default', background = vim.o.background, terminal = terminal }
end

local function restore()
  if not previous then return end
  local saved = previous
  previous = nil
  if vim.g.colors_name ~= 'chroma' then return end
  vim.g.colors_name = nil
  vim.o.background = saved.background
  if not pcall(vim.cmd.colorscheme, saved.name) then vim.cmd.colorscheme('default') end
  for i = 0, 15 do vim.g['terminal_color_' .. i] = saved.terminal[i] end
end

local function refresh()
  local next_palette = read_palette()
  if next_palette == nil then return end
  if not next_palette then
    palette = nil
    restore()
    return
  end
  if vim.g.colors_name == 'chroma' and vim.deep_equal(next_palette, palette) then return end
  palette = next_palette
  if vim.g.colors_name ~= 'chroma' then remember() end
  vim.cmd.colorscheme('chroma')
end

local function close_watcher()
  if watcher then
    watcher:stop()
    watcher:close()
  end
  watcher, watched = nil, nil
end

local function watch()
  local target = path
  local parent = vim.fs.dirname(target)
  while parent ~= '/' and not uv.fs_stat(parent) do
    target, parent = parent, vim.fs.dirname(parent)
  end
  local wanted = vim.fs.basename(target)
  if watched == parent then return end
  close_watcher()
  watcher = uv.new_fs_event()
  local debounce = timer
  local ok = watcher:start(parent, {}, function(err, filename)
    if not err and filename and filename ~= wanted then return end
    debounce:start(75, 0, vim.schedule_wrap(function()
      if timer ~= debounce then return end
      if err then close_watcher() end
      watch()
      refresh()
    end))
  end)
  if ok then watched = parent else close_watcher() end
end

local function close_handles()
  close_watcher()
  if timer then
    timer:stop()
    timer:close()
    timer = nil
  end
end

function M.stop()
  close_handles()
  if group then vim.api.nvim_del_augroup_by_id(group); group = nil end
  restore()
  palette = nil
end

function M.setup(opts)
  M.stop()
  local config = vim.env.XDG_CONFIG_HOME
  if not config or config:sub(1, 1) ~= '/' then config = vim.env.HOME .. '/.config' end
  path = vim.fs.normalize((opts and opts.path) or (config .. '/chroma/generated/neovim/palette.json'))
  timer = uv.new_timer()
  group = vim.api.nvim_create_augroup('ChromaPalette', { clear = true })
  vim.api.nvim_create_autocmd('VimLeavePre', { group = group, callback = close_handles })
  watch()
  refresh()
end

---Display name of the palette currently shown by the Chroma colorscheme.
function M.name()
  if vim.g.colors_name ~= 'chroma' or not palette then return nil end
  return type(palette.name) == 'string' and palette.name or nil
end

function M.colors()
  assert(palette, 'Chroma has no active palette; enable the integration first')
  require('chroma.highlights').apply(palette)
end

return M
