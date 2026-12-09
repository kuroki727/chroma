local M = {}

local function luminance(hex)
  local function channel(i)
    local value = tonumber(hex:sub(i, i + 1), 16) / 255
    return value <= 0.04045 and value / 12.92 or ((value + 0.055) / 1.055) ^ 2.4
  end
  return 0.2126 * channel(2) + 0.7152 * channel(4) + 0.0722 * channel(6)
end

local function readable(fg, bg, fallback)
  local a, b = luminance(fg), luminance(bg)
  return (math.max(a, b) + 0.05) / (math.min(a, b) + 0.05) >= 4.5 and fg or fallback
end

function M.apply(palette)
  local c, ansi = palette.colors, palette.ansi
  local bg, fg, float = c.background, c.foreground, c.surfaceElevated
  local function code_tone(tone)
    return readable(readable(tone, bg, fg), c.surface, fg)
  end
  local accent = code_tone(c.accent)
  local selected = { fg = c.selectionForeground, bg = c.selection }
  local search = { fg = c.accentForeground, bg = c.accent }
  local groups = {
    Normal = { fg = fg, bg = bg },
    NormalFloat = { fg = fg, bg = float },
    FloatBorder = { fg = c.border, bg = float },
    FloatTitle = { fg = readable(c.accent, float, fg), bg = float, bold = true },
    CursorLine = { bg = c.surface },
    CursorColumn = { bg = c.surface },
    CursorLineNr = { fg = readable(c.accent, c.surface, fg), bg = c.surface, bold = true },
    LineNr = { fg = c.foregroundSecondary },
    SignColumn = { bg = bg },
    FoldColumn = { fg = c.foregroundSecondary, bg = bg },
    Folded = { fg = c.foregroundSecondary, bg = c.surface },
    NonText = { fg = c.border },
    WinSeparator = { fg = c.border },
    Visual = selected,
    Search = selected,
    IncSearch = search,
    CurSearch = search,
    MatchParen = { fg = accent, bold = true, underline = true },
    Pmenu = { fg = fg, bg = float },
    PmenuSel = selected,
    PmenuMatch = { fg = readable(c.accent, float, fg), bold = true },
    PmenuMatchSel = { fg = c.selectionForeground, bg = c.selection, bold = true },
    PmenuSbar = { bg = c.surface },
    PmenuThumb = { bg = c.border },
    StatusLine = { fg = fg, bg = float },
    StatusLineNC = { fg = c.foregroundSecondary, bg = c.surface },
    Directory = { fg = accent },
    Comment = { fg = c.foregroundMuted, italic = true },
    Constant = { fg = code_tone(ansi[6]) },
    String = { fg = code_tone(ansi[3]) },
    Number = { fg = code_tone(ansi[4]) },
    Identifier = { fg = fg },
    Function = { fg = code_tone(ansi[5]) },
    Statement = { fg = code_tone(ansi[6]), bold = true },
    Operator = { fg = c.foregroundSecondary },
    Type = { fg = code_tone(ansi[7]) },
    PreProc = { fg = accent },
    Special = { fg = c.info },
    DiagnosticUnnecessary = { fg = c.foregroundMuted },
    DiagnosticDeprecated = { strikethrough = true },
    DiffAdd = { fg = c.success, bg = c.surface },
    DiffChange = { fg = c.info, bg = c.surface },
    DiffDelete = { fg = c.error, bg = c.surface },
    DiffText = selected,
    MiniPickMatchCurrent = selected,
    MiniPickMatchMarked = selected,
    MiniPickMatchRanges = { fg = readable(c.accent, float, fg), bold = true },
    MiniPickPrompt = { fg = readable(c.accent, float, fg), bold = true },
  }
  local links = {
    Character = 'String', Float = 'Number', Boolean = 'Constant', Keyword = 'Statement',
    ErrorMsg = 'DiagnosticError', WarningMsg = 'DiagnosticWarn', MoreMsg = 'DiagnosticInfo',
    PmenuKind = 'Pmenu', PmenuExtra = 'Pmenu',
    PmenuKindSel = 'PmenuSel', PmenuExtraSel = 'PmenuSel',
    ['@variable'] = 'Identifier', ['@variable.builtin'] = 'Special',
    ['@variable.parameter'] = 'Identifier', ['@variable.member'] = 'Identifier',
    ['@constant'] = 'Constant', ['@constant.builtin'] = 'Special', ['@string'] = 'String',
    ['@number'] = 'Number', ['@number.float'] = 'Number', ['@boolean'] = 'Constant',
    ['@function'] = 'Function', ['@function.method'] = 'Function', ['@type'] = 'Type',
    ['@constructor'] = 'Type', ['@keyword'] = 'Statement', ['@operator'] = 'Operator',
    ['@comment'] = 'Comment', ['@punctuation'] = 'Operator', ['@module'] = 'Type',
    ['@lsp.type.namespace'] = 'Type', ['@lsp.type.class'] = 'Type',
    ['@lsp.type.struct'] = 'Type', ['@lsp.type.enum'] = 'Type',
    ['@lsp.type.interface'] = 'Type', ['@lsp.type.typeParameter'] = 'Type',
    ['@lsp.type.type'] = 'Type', ['@lsp.type.function'] = 'Function',
    ['@lsp.type.method'] = 'Function', ['@lsp.type.macro'] = 'PreProc',
    ['@lsp.type.variable'] = 'Identifier', ['@lsp.type.parameter'] = 'Identifier',
    ['@lsp.type.property'] = 'Identifier', ['@lsp.type.enumMember'] = 'Constant',
    ['@lsp.mod.readonly'] = 'Constant', ['@lsp.mod.deprecated'] = 'DiagnosticDeprecated',
    GitSignsAdd = 'DiagnosticOk', GitSignsChange = 'DiagnosticInfo', GitSignsDelete = 'DiagnosticError',
    GitSignsTopdelete = 'GitSignsDelete', GitSignsChangedelete = 'GitSignsChange',
    GitSignsUntracked = 'GitSignsAdd',
    MiniPickNormal = 'NormalFloat', MiniPickBorder = 'FloatBorder', MiniPickBorderText = 'FloatTitle',
    MiniPickBorderBusy = 'FloatTitle', MiniPickHeader = 'FloatTitle',
    MiniPickIconDirectory = 'Directory', MiniPickIconFile = 'NormalFloat',
    MiniPickPreviewLine = 'CursorLine', MiniPickPreviewRegion = 'Visual',
  }
  for severity, role in pairs({ Error = 'error', Warn = 'warning', Info = 'info', Hint = 'foregroundMuted', Ok = 'success' }) do
    local tone = c[role]
    groups['Diagnostic' .. severity] = { fg = tone }
    groups['DiagnosticUnderline' .. severity] = { sp = tone, undercurl = true }
    groups['DiagnosticFloating' .. severity] = { fg = readable(tone, float, fg), bg = float }
    groups['DiagnosticVirtualText' .. severity] = { fg = readable(tone, c.surface, fg), bg = c.surface }
    links['DiagnosticSign' .. severity] = 'Diagnostic' .. severity
  end

  vim.g.colors_name = nil
  vim.o.background = luminance(bg) < 0.179 and 'dark' or 'light'
  vim.cmd.highlight('clear')
  vim.g.colors_name = 'chroma'
  for name, spec in pairs(groups) do vim.api.nvim_set_hl(0, name, spec) end
  for name, target in pairs(links) do vim.api.nvim_set_hl(0, name, { link = target }) end
  for i = 0, 15 do vim.g['terminal_color_' .. i] = ansi[i + 1] end
end

return M
