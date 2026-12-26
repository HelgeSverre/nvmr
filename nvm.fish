# nvm (native) for fish. Install as ~/.config/fish/conf.d/nvm.fish (or source it from config.fish).
# NVM_LAZY=1 skips the startup auto-use (run `nvm use` yourself); the cd hook below still applies.
if not set -q NVM_DIR
    if set -q XDG_CONFIG_HOME; and test -n "$XDG_CONFIG_HOME"
        set -gx NVM_DIR $XDG_CONFIG_HOME/nvm
    else
        set -gx NVM_DIR $HOME/.nvm
    end
end

function __nvmr_exe
    if test -n "$NVMR_EXE"
        echo $NVMR_EXE
    else
        echo $NVM_DIR/nvmr
    end
end

function nvm
    if test (count $argv) -lt 1
        set argv --help
    end
    set -l tmp 0
    set -l f ""
    if test -d "$NVM_DIR/.cache"; and test -w "$NVM_DIR/.cache"
        set f "$NVM_DIR/.cache/eval.$fish_pid"
    else if not test -d "$NVM_DIR/.cache"; and test -w "$NVM_DIR"
        set f "$NVM_DIR/.cache/eval.$fish_pid"
    else
        set tmp 1
        set -l tdir /tmp
        if set -q TMPDIR; and test -n "$TMPDIR"
            set tdir "$TMPDIR"
        end
        set f (command mktemp "$tdir/nvm-eval.XXXXXX" 2>/dev/null; or command mktemp "/tmp/nvm-eval.XXXXXX" 2>/dev/null)
        if test -z "$f"
            echo "nvm: could not create a temporary eval file (mktemp failed; check \$TMPDIR)" >&2
            return 1
        end
    end
    set -l core (__nvmr_exe)
    env NVM_EVAL_FILE=$f NVM_SHELL=fish $core $argv
    set -l rc $status
    if test -s $f
        source $f
        : >$f
    end
    if test $tmp -eq 1
        command rm -f $f
    end
    return $rc
end

function nvm_find_up
    set -l d $PWD
    while test -n "$d"; and not test -f "$d/$argv[1]"
        set d (string replace -r '/[^/]*$' '' -- $d)
    end
    echo $d
end

function nvm_find_nvmrc
    set -l d (nvm_find_up .nvmrc)
    test -e "$d/.nvmrc"; and echo "$d/.nvmrc"
end

function nvm_ls_current
    set -l c (__nvmr_exe)
    command $c current
end
function nvm_version
    set -l c (__nvmr_exe)
    command $c version $argv
end

# auto-switch on directory change (no process is spawned when nothing changes beyond nvmr itself)
function __nvm_cd --on-variable PWD
    nvm __auto cd >/dev/null 2>&1
end

if not set -q NVM_LAZY
    nvm __auto use >/dev/null 2>&1
end
