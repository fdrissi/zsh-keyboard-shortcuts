# ShortTerm: hold Control or Option at the prompt, and that key's shortcuts appear below it.
#
# While the prompt waits for input, a small watcher (the Rust program that comes with this file)
# looks at which modifier is held and sends the sheet to show. Your typing passes through neither.

# Over ssh, the keyboard is on another computer.
[[ -o zle && $OSTYPE == darwin* && -z $SSH_CONNECTION ]] || return 0
typeset -g _shortterm_program=${${(%):-%x}:A:h}/shortterm
[[ -x $_shortterm_program ]] || _shortterm_program=${_shortterm_program:h}/target/release/shortterm
if [[ ! -x $_shortterm_program ]]; then
  print -u2 "ShortTerm: its program is missing. Run 'cargo build --release' in ${_shortterm_program:h:h:h}," \
    "or install the download: https://github.com/fdrissi/zsh-keyboard-shortcuts#install"
  return 0
fi
zmodload zsh/system zsh/parameter || return 0
autoload -Uz add-zle-hook-widget add-zsh-hook

# These keep their values when this file is loaded again, so the watcher goes on.
typeset -gi _shortterm_in _shortterm_out  # pipes: sheets from the watcher, 1 or 0 to it
typeset -gi _shortterm_shown
typeset -g _shortterm_sheet _shortterm_reports  # focus reports: h is on, anything else is off

_shortterm_start() {
  emulate -L zsh
  setopt no_monitor no_notify
  local in out
  # The subshell ends at once, so the watcher is not a child of this shell. If it were, the terminal
  # could warn about a running program when you close the tab.
  coproc ( $_shortterm_program & )
  _shortterm_forget_job
  exec {in}<&p {out}>&p
  coproc :  # makes zsh drop its own copies of the pipes
  _shortterm_forget_job
  # Reopened so that programs started from the prompt do not inherit the pipes: the watcher ends
  # when they close.
  sysopen -r -o cloexec -u _shortterm_in /dev/fd/$in
  sysopen -w -o cloexec -u _shortterm_out /dev/fd/$out
  exec {in}<&- {out}>&-
  zle -F $_shortterm_in _shortterm_receive
}

# Takes the job just started off the job list, so zsh does not announce that it is done.
_shortterm_forget_job() {
  local job
  for job in ${(k)jobstates[(R)*:$!=*]}; do disown %$job; done 2>/dev/null
}

# The watcher is gone. Everything stays off until the next shell.
_shortterm_stop() {
  zle -F $_shortterm_in
  exec {_shortterm_in}<&- {_shortterm_out}>&-
  _shortterm_out=-1
  _shortterm_report l
}

# A sheet has arrived, or an empty one to remove it. This is not a widget, so to zsh nothing has
# happened: pressing Up again or deleting one more word still continues what came before.
_shortterm_receive() {
  emulate -L zsh
  if ! IFS= read -r -d '' -u $_shortterm_in _shortterm_sheet; then
    _shortterm_stop
    _shortterm_sheet=
  fi
  if [[ -n $_shortterm_sheet ]]; then
    zle _shortterm_show -w -f nolast
  else
    _shortterm_hide
  fi
}

# Shows the sheet the way Tab shows completions, so zsh itself clears it on Enter and Ctrl+C.
_shortterm_show() {
  emulate -L zsh
  setopt no_auto_menu  # or zsh would take this for a first Tab, and open a menu on the next one
  local -a lines=("${(@f)_shortterm_sheet}")
  # A history search needs the space below the prompt. While a Tab menu is open, the list fails.
  if [[ $LASTWIDGET != zle-isearch-update ]] && (( $#lines + BUFFERLINES <= LINES )) &&
    zle _shortterm_list -f nolast 2>/dev/null; then
    _shortterm_shown=1
    zle -R
  fi
  # Words deleted in a row are pasted back together. Keep the row going.
  case $LASTWIDGET in
    *kill-*) zle -f kill ;;
    yank*) zle -f yank ;;
  esac
}

_shortterm_complete() {
  compadd -x "$_shortterm_sheet"
  return 0  # compadd fails, because it added text but no completions
}

_shortterm_hide() {
  (( _shortterm_shown )) && zle -Rc
  _shortterm_shown=0
}

# The watcher rests unless the prompt is waiting and this tab has the focus.
_shortterm_tell() { (( _shortterm_out > 0 )) && print -nu $_shortterm_out $1 2>/dev/null }
_shortterm_focus() { _shortterm_tell 1 }
_shortterm_unfocus() { _shortterm_tell 0 }

# Asks the terminal to report when this tab gains (^[[I) or loses (^[[O) the focus, or to stop.
_shortterm_report() {
  [[ $1 == ${_shortterm_reports:-l} ]] && return
  _shortterm_reports=$1
  print -n "\e[?1004$1"
}

# Runs after every key. Reports arrive like key presses, so there are none when one could end up in
# the next command, or come between commands that belong together, such as Up and Up.
_shortterm_pre_redraw() {
  if [[ $LASTWIDGET == *(accept|complete|history|search|line-or|kill-|yank|last|earlier)* ]]; then
    _shortterm_report l
  elif (( _shortterm_out > 0 && ! PENDING )); then
    _shortterm_report h
  fi
}

_shortterm_line_init() {
  _shortterm_shown=0
  (( _shortterm_out )) || _shortterm_start
  _shortterm_tell 1 && (( ! PENDING )) && _shortterm_report h
}
_shortterm_line_finish() { _shortterm_tell 0; _shortterm_report l }

zmodload zsh/compctl  # basic Tab completion, which zsh leaves out once a widget like the next one exists
zle -C _shortterm_list list-choices _shortterm_complete
zle -N _shortterm_show
zle -N _shortterm_focus
zle -N _shortterm_unfocus
() {
  local map
  for map in emacs viins vicmd; do bindkey -M $map '^[[I' _shortterm_focus '^[[O' _shortterm_unfocus; done
  # Any other command would close a Tab menu.
  bindkey -M menuselect '^[[I' redisplay '^[[O' redisplay 2>/dev/null
}
add-zle-hook-widget line-init _shortterm_line_init
add-zle-hook-widget line-pre-redraw _shortterm_pre_redraw
add-zle-hook-widget line-finish _shortterm_line_finish
add-zle-hook-widget isearch-update _shortterm_hide
add-zsh-hook zshexit _shortterm_line_finish
