//! Written by rs/spoken.gen.mjs from runs of the TypeScript. Do not edit.

use super::{Excerpt, Failure, Help, Phrases};
use crate::mcp::FaultKind;

/// Every language yargs has a file for; the ones in `PHRASES` are in this table.
pub static YARGS_LOCALES: &[&str] = &["be", "cs", "de", "en", "es", "fi", "fr", "he", "hi", "hu", "id", "it", "ja", "ka", "ko", "nb", "nl", "nn", "pirate", "pl", "pt", "pt_BR", "ru", "th", "tr", "uk_UA", "uz", "zh_CN", "zh_TW"];

pub static PHRASES: &[Phrases] = &[
    Phrases { locale: "en", too_few: ["Not enough non-option arguments: got %s, need at least %s", "Not enough non-option arguments: got %s, need at least %s"], unknown: ["Unknown argument: %s", "Unknown arguments: %s"] },
    Phrases { locale: "zh_CN", too_few: ["缺少 non-option 参数：传入了 %s 个, 至少需要 %s 个", "缺少 non-option 参数：传入了 %s 个, 至少需要 %s 个"], unknown: ["无法识别的选项：%s", "无法识别这些选项：%s"] },
    Phrases { locale: "zh_TW", too_few: ["non-option 引數不足：只傳入了 %s 個, 至少要 %s 個", "non-option 引數不足：只傳入了 %s 個, 至少要 %s 個"], unknown: ["未知的引數：%s", "未知的引數：%s"] },
    Phrases { locale: "ja", too_few: ["オプションではない引数が %s 個では不足しています。少なくとも %s 個の引数が必要です:", "オプションではない引数が %s 個では不足しています。少なくとも %s 個の引数が必要です:"], unknown: ["未知の引数です: %s", "未知の引数です: %s"] },
    Phrases { locale: "ko", too_few: ["옵션이 아닌 인수가 충분하지 않습니다: %s개 입력받음, 최소 %s개 입력 필요", "옵션이 아닌 인수가 충분하지 않습니다: %s개 입력받음, 최소 %s개 입력 필요"], unknown: ["알 수 없는 인수입니다: %s", "알 수 없는 인수입니다: %s"] },
];

/// `qqdocs completion`, by the kind of shell.
pub static COMPLETIONS: &[(&str, &str)] = &[
    ("sh", r#"###-begin-qqdocs-completions-###
#
# yargs command completion script
#
# Installation: qqdocs completion >> ~/.bashrc
#    or qqdocs completion >> ~/.bash_profile on OSX.
#
_qqdocs_yargs_completions()
{
    local cur_word args type_list

    cur_word="${COMP_WORDS[COMP_CWORD]}"
    args=("${COMP_WORDS[@]}")

    # ask yargs to generate completions.
    # see https://stackoverflow.com/a/40944195/7080036 for the spaces-handling awk
    mapfile -t type_list < <(qqdocs --get-yargs-completions "${args[@]}")
    mapfile -t COMPREPLY < <(compgen -W "$( printf '%q ' "${type_list[@]}" )" -- "${cur_word}" |
        awk '/ / { print "\""$0"\"" } /^[^ ]+$/ { print $0 }')

    # if no match was found, fall back to filename completion
    if [ ${#COMPREPLY[@]} -eq 0 ]; then
      COMPREPLY=()
    fi

    return 0
}
complete -o bashdefault -o default -F _qqdocs_yargs_completions qqdocs
###-end-qqdocs-completions-###

"#),
    ("zsh", r#"#compdef qqdocs
###-begin-qqdocs-completions-###
#
# yargs command completion script
#
# Installation: qqdocs completion >> ~/.zshrc
#    or qqdocs completion >> ~/.zprofile on OSX.
#
_qqdocs_yargs_completions()
{
  local reply
  local si=$IFS
  IFS=$'
' reply=($(COMP_CWORD="$((CURRENT-1))" COMP_LINE="$BUFFER" COMP_POINT="$CURSOR" qqdocs --get-yargs-completions "${words[@]}"))
  IFS=$si
  if [[ ${#reply} -gt 0 ]]; then
    _describe 'values' reply
  else
    _default
  fi
}
if [[ "${zsh_eval_context[-1]}" == "loadautofunc" ]]; then
  _qqdocs_yargs_completions "$@"
else
  compdef _qqdocs_yargs_completions qqdocs
fi
###-end-qqdocs-completions-###

"#),
    ("fish", r#"###-begin-qqdocs-completions-###
#
# yargs command completion script
#
# Installation: qqdocs completion > ~/.config/fish/completions/qqdocs.fish
#
complete -f -c qqdocs -a '(qqdocs --get-yargs-completions (commandline -o)[2..-1])'
###-end-qqdocs-completions-###

"#),
];

/// Lines of src/index.ts around an error, plain and coloured.
pub static EXCERPTS: &[Excerpt] = &[
    Excerpt {
        plain: "68 |   const maxAttempts = Math.max(1, Math.floor(opts.maxAttempts ?? DEFAULT_FETCH_RETRY_MAX_ATTEMPTS));\n69 |   const retryNetworkErrors = opts.retryNetworkErrors ?? true;\n70 | \n71 |   for (let attempt = 1; attempt <= maxAttempts; attempt += 1) {\n72 |     try {\n73 |       const res = await fetchImpl(url, init);\n                             ^\n",
        coloured: "\x1b[0m\x1b[1m68 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m maxAttempts = Math\x1b[0m\x1b[3m\x1b[1m.max\x1b[0m(\x1b[0m\x1b[33m1\x1b[0m, Math\x1b[0m\x1b[3m\x1b[1m.floor\x1b[0m(opts.maxAttempts ?? DEFAULT_FETCH_RETRY_MAX_ATTEMPTS))\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m69 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m retryNetworkErrors = opts.retryNetworkErrors ?? \x1b[0m\x1b[33mtrue\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m70 |\x1b[0m \n\x1b[0m\x1b[1m71 |\x1b[0m   \x1b[0m\x1b[35mfor\x1b[0m (\x1b[0m\x1b[35mlet\x1b[0m attempt = \x1b[0m\x1b[33m1\x1b[0m\x1b[0m\x1b[2m;\x1b[0m attempt \x1b[0m<\x1b[0m= maxAttempts\x1b[0m\x1b[2m;\x1b[0m attempt += \x1b[0m\x1b[33m1\x1b[0m) {\n\x1b[0m\x1b[1m72 |\x1b[0m     \x1b[0m\x1b[35mtry\x1b[0m {\n\x1b[0m\x1b[1m73 |\x1b[0m       \x1b[0m\x1b[35mconst\x1b[0m res = \x1b[0m\x1b[35mawait\x1b[0m fetchImpl(url, init)\x1b[0m\x1b[2m;\x1b[0m\n                             \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "104 |       id: 1,\n105 |       method,\n106 |       params,\n107 |     }),\n108 |   }, { retryNetworkErrors: opts.retryNetworkErrors });\n109 |   const body = await res.text();\n                               ^\n",
        coloured: "\x1b[0m\x1b[1m104 |\x1b[0m       id: \x1b[0m\x1b[33m1\x1b[0m,\n\x1b[0m\x1b[1m105 |\x1b[0m       method,\n\x1b[0m\x1b[1m106 |\x1b[0m       params,\n\x1b[0m\x1b[1m107 |\x1b[0m     }),\n\x1b[0m\x1b[1m108 |\x1b[0m   }, { retryNetworkErrors: opts.retryNetworkErrors })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m109 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m body = \x1b[0m\x1b[35mawait\x1b[0m res\x1b[0m\x1b[3m\x1b[1m.text\x1b[0m()\x1b[0m\x1b[2m;\x1b[0m\n                               \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "109 |   const body = await res.text();\n110 |   const j = parseJsonResponseBody(body);\n111 |   if (!res.ok) {\n112 |     const msg = extractMcpErrorMessage(j) ?? body;\n113 |     const suffix = msg ? `: ${summarizeText(msg, 160)}` : \"\";\n114 |     throw new Error(`MCP HTTP ${res.status} ${res.statusText}${suffix}`);\n                    ^\n",
        coloured: "\x1b[0m\x1b[1m109 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m body = \x1b[0m\x1b[35mawait\x1b[0m res\x1b[0m\x1b[3m\x1b[1m.text\x1b[0m()\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m110 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m j = parseJsonResponseBody(body)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m111 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (!res.ok) {\n\x1b[0m\x1b[1m112 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m msg = extractMcpErrorMessage(j) ?? body\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m113 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m suffix = msg ? \x1b[0m\x1b[32m`: \x1b[0m${summarizeText(msg, \x1b[0m\x1b[33m160\x1b[0m)}\x1b[0m\x1b[32m`\x1b[0m : \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m114 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`MCP HTTP \x1b[0m${res.status}\x1b[0m\x1b[32m \x1b[0m${res.statusText}\x1b[0m\x1b[32m\x1b[0m${suffix}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                    \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "113 |     const suffix = msg ? `: ${summarizeText(msg, 160)}` : \"\";\n114 |     throw new Error(`MCP HTTP ${res.status} ${res.statusText}${suffix}`);\n115 |   }\n116 |   if (!j || Array.isArray(j) || typeof j !== \"object\") {\n117 |     const suffix = body ? `: ${summarizeText(body, 160)}` : \"\";\n118 |     throw new Error(`Invalid MCP response JSON${suffix}`);\n                    ^\n",
        coloured: "\x1b[0m\x1b[1m113 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m suffix = msg ? \x1b[0m\x1b[32m`: \x1b[0m${summarizeText(msg, \x1b[0m\x1b[33m160\x1b[0m)}\x1b[0m\x1b[32m`\x1b[0m : \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m114 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`MCP HTTP \x1b[0m${res.status}\x1b[0m\x1b[32m \x1b[0m${res.statusText}\x1b[0m\x1b[32m\x1b[0m${suffix}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m115 |\x1b[0m   }\n\x1b[0m\x1b[1m116 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (!j || Array\x1b[0m\x1b[3m\x1b[1m.isArray\x1b[0m(j) || \x1b[0m\x1b[35mtypeof\x1b[0m j !== \x1b[0m\x1b[32m\"object\"\x1b[0m) {\n\x1b[0m\x1b[1m117 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m suffix = body ? \x1b[0m\x1b[32m`: \x1b[0m${summarizeText(body, \x1b[0m\x1b[33m160\x1b[0m)}\x1b[0m\x1b[32m`\x1b[0m : \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m118 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`Invalid MCP response JSON\x1b[0m${suffix}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                    \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "117 |     const suffix = body ? `: ${summarizeText(body, 160)}` : \"\";\n118 |     throw new Error(`Invalid MCP response JSON${suffix}`);\n119 |   }\n120 |   if (j.error) {\n121 |     const msg = j.error?.data?.message ?? j.error?.message ?? JSON.stringify(j.error);\n122 |     throw new Error(`MCP error: ${msg}`);\n                    ^\n",
        coloured: "\x1b[0m\x1b[1m117 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m suffix = body ? \x1b[0m\x1b[32m`: \x1b[0m${summarizeText(body, \x1b[0m\x1b[33m160\x1b[0m)}\x1b[0m\x1b[32m`\x1b[0m : \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m118 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`Invalid MCP response JSON\x1b[0m${suffix}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m119 |\x1b[0m   }\n\x1b[0m\x1b[1m120 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (j.error) {\n\x1b[0m\x1b[1m121 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m msg = j.error?.data?.message ?? j.error?.message ?? JSON\x1b[0m\x1b[3m\x1b[1m.stringify\x1b[0m(j.error)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m122 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`MCP error: \x1b[0m${msg}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                    \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "126 | \n127 | async function mcpCall(url: string, tool: string, args: Record<string, unknown> = {}, opts: McpCallOptions = {}): Promise<any> {\n128 |   const result = await mcpRequest(url, \"tools/call\", { name: tool, arguments: args }, opts);\n129 |   await incrementUsage().catch(() => {});\n130 |   const j = result as any;\n131 |   if (j.structuredContent !== undefined) return j.structuredContent;\n            ^\n",
        coloured: "\x1b[0m\x1b[1m126 |\x1b[0m \n\x1b[0m\x1b[1m127 |\x1b[0m \x1b[0m\x1b[35masync\x1b[0m \x1b[0m\x1b[35mfunction\x1b[0m mcpCall(url: \x1b[0m\x1b[34mstring\x1b[0m, tool: \x1b[0m\x1b[34mstring\x1b[0m, args: Record\x1b[0m<\x1b[0m\x1b[0m\x1b[34mstring\x1b[0m, \x1b[0m\x1b[34munknown\x1b[0m> = {}, opts: McpCallOptions = {}): Promise\x1b[0m<\x1b[0m\x1b[0m\x1b[34many\x1b[0m> {\n\x1b[0m\x1b[1m128 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m result = \x1b[0m\x1b[35mawait\x1b[0m mcpRequest(url, \x1b[0m\x1b[32m\"tools/call\"\x1b[0m, { name: tool, arguments: args }, opts)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m129 |\x1b[0m   \x1b[0m\x1b[35mawait\x1b[0m incrementUsage()\x1b[0m\x1b[3m\x1b[1m.catch\x1b[0m(() => {})\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m130 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m j = result \x1b[0m\x1b[34mas\x1b[0m \x1b[0m\x1b[34many\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m131 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (j.structuredContent !== \x1b[0m\x1b[33mundefined\x1b[0m) \x1b[0m\x1b[35mreturn\x1b[0m j.structuredContent\x1b[0m\x1b[2m;\x1b[0m\n            \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "132 |   const text = j.content?.[0]?.text ?? \"{}\";\n133 |   try {\n134 |     return JSON.parse(text);\n135 |   } catch (error) {\n136 |     const message = error instanceof Error ? error.message : String(error);\n137 |     throw new Error(`MCP tool \"${tool}\" returned non-JSON content: ${message}: ${summarizeText(text, 160)}`);\n                    ^\n",
        coloured: "\x1b[0m\x1b[1m132 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m text = j.content?.[\x1b[0m\x1b[33m0\x1b[0m]?.text ?? \x1b[0m\x1b[32m\"{}\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m133 |\x1b[0m   \x1b[0m\x1b[35mtry\x1b[0m {\n\x1b[0m\x1b[1m134 |\x1b[0m     \x1b[0m\x1b[35mreturn\x1b[0m JSON\x1b[0m\x1b[3m\x1b[1m.parse\x1b[0m(text)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m135 |\x1b[0m   } \x1b[0m\x1b[35mcatch\x1b[0m (error) {\n\x1b[0m\x1b[1m136 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m message = error \x1b[0m\x1b[35minstanceof\x1b[0m Error ? error.message : String(error)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m137 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`MCP tool \"\x1b[0m${tool}\x1b[0m\x1b[32m\" returned non-JSON content: \x1b[0m${message}\x1b[0m\x1b[32m: \x1b[0m${summarizeText(text, \x1b[0m\x1b[33m160\x1b[0m)}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                    \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "404 |   const startedAt = Date.now();\n405 |   let lastProgress = -1;\n406 | \n407 |   while (true) {\n408 |     const progress = await getImportProgress(taskId);\n409 |     if (progress.progress !== lastProgress) {\n              ^\n",
        coloured: "\x1b[0m\x1b[1m404 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m startedAt = Date\x1b[0m\x1b[3m\x1b[1m.now\x1b[0m()\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m405 |\x1b[0m   \x1b[0m\x1b[35mlet\x1b[0m lastProgress = -\x1b[0m\x1b[33m1\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m406 |\x1b[0m \n\x1b[0m\x1b[1m407 |\x1b[0m   \x1b[0m\x1b[35mwhile\x1b[0m (\x1b[0m\x1b[33mtrue\x1b[0m) {\n\x1b[0m\x1b[1m408 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m progress = \x1b[0m\x1b[35mawait\x1b[0m getImportProgress(taskId)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m409 |\x1b[0m     \x1b[0m\x1b[35mif\x1b[0m (progress.progress !== lastProgress) {\n              \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "410 |       opts.onProgress?.(progress);\n411 |       lastProgress = progress.progress;\n412 |     }\n413 |     if ((progress.progress ?? 0) >= 100) return progress;\n414 |     if (Date.now() - startedAt >= timeoutMs) {\n415 |       throw new Error(`Import timed out after ${timeoutMs}ms (last progress: ${progress.progress ?? 0}%).`);\n                      ^\n",
        coloured: "\x1b[0m\x1b[1m410 |\x1b[0m       opts.onProgress?.(progress)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m411 |\x1b[0m       lastProgress = progress.progress\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m412 |\x1b[0m     }\n\x1b[0m\x1b[1m413 |\x1b[0m     \x1b[0m\x1b[35mif\x1b[0m ((progress.progress ?? \x1b[0m\x1b[33m0\x1b[0m) >= \x1b[0m\x1b[33m100\x1b[0m) \x1b[0m\x1b[35mreturn\x1b[0m progress\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m414 |\x1b[0m     \x1b[0m\x1b[35mif\x1b[0m (Date\x1b[0m\x1b[3m\x1b[1m.now\x1b[0m() - startedAt >= timeoutMs) {\n\x1b[0m\x1b[1m415 |\x1b[0m       \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`Import timed out after \x1b[0m${timeoutMs}\x1b[0m\x1b[32mms (last progress: \x1b[0m${progress.progress ?? \x1b[0m\x1b[33m0\x1b[0m}\x1b[0m\x1b[32m%).`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                      \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "432 |   const fileName = opts.fileName ?? basename(filePath);\n433 |   const fileSize = bytes.length;\n434 |   const fileMd5 = createHash(\"md5\").update(bytes).digest(\"hex\");\n435 |   const prepared = await preImportFile(fileName, fileSize, fileMd5);\n436 | \n437 |   await uploadImportBytes(prepared.upload_url, bytes);\n                                ^\n",
        coloured: "\x1b[0m\x1b[1m432 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileName = opts.fileName ?? basename(filePath)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m433 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileSize = bytes.length\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m434 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileMd5 = createHash(\x1b[0m\x1b[32m\"md5\"\x1b[0m)\x1b[0m\x1b[3m\x1b[1m.update\x1b[0m(bytes)\x1b[0m\x1b[3m\x1b[1m.digest\x1b[0m(\x1b[0m\x1b[32m\"hex\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m435 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m prepared = \x1b[0m\x1b[35mawait\x1b[0m preImportFile(fileName, fileSize, fileMd5)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m436 |\x1b[0m \n\x1b[0m\x1b[1m437 |\x1b[0m   \x1b[0m\x1b[35mawait\x1b[0m uploadImportBytes(prepared.upload_url, bytes)\x1b[0m\x1b[2m;\x1b[0m\n                                \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "441 |     fileSize,\n442 |     fileMd5,\n443 |     fileKey: prepared.file_key,\n444 |     taskId: prepared.task_id,\n445 |   });\n446 |   const progress = await waitForImport(started.task_id, opts);\n                                             ^\n",
        coloured: "\x1b[0m\x1b[1m441 |\x1b[0m     fileSize,\n\x1b[0m\x1b[1m442 |\x1b[0m     fileMd5,\n\x1b[0m\x1b[1m443 |\x1b[0m     fileKey: prepared.file_key,\n\x1b[0m\x1b[1m444 |\x1b[0m     taskId: prepared.task_id,\n\x1b[0m\x1b[1m445 |\x1b[0m   })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m446 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m progress = \x1b[0m\x1b[35mawait\x1b[0m waitForImport(started.task_id, opts)\x1b[0m\x1b[2m;\x1b[0m\n                                             \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "840 |     console.log(\"Usage: qqdocs rename <file-id-or-url> <new-title>\");\n841 |     return;\n842 |   }\n843 |   const fileId = await resolveFileId(fileIdOrUrl);\n844 |   const result = await renameDoc(fileId, title);\n845 |   printObject({ file_id: fileId, title: result.title ?? title, trace_id: result.trace_id });\n                                              ^\n",
        coloured: "\x1b[0m\x1b[1m840 |\x1b[0m     console\x1b[0m\x1b[3m\x1b[1m.log\x1b[0m(\x1b[0m\x1b[32m\"Usage: qqdocs rename <file-id-or-url> <new-title>\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m841 |\x1b[0m     \x1b[0m\x1b[35mreturn\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m842 |\x1b[0m   }\n\x1b[0m\x1b[1m843 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileId = \x1b[0m\x1b[35mawait\x1b[0m resolveFileId(fileIdOrUrl)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m844 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m result = \x1b[0m\x1b[35mawait\x1b[0m renameDoc(fileId, title)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m845 |\x1b[0m   printObject({ file_id: fileId, title: result.title ?? title, trace_id: result.trace_id })\x1b[0m\x1b[2m;\x1b[0m\n                                              \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "847 | \n848 | export async function cmdDocsCopy(fileIdOrUrl: string, opts: { title?: string } = {}) {\n849 |   if (!fileIdOrUrl) { console.log(\"Usage: qqdocs cp <file-id-or-url-or-filename> [--title <new-title>]\"); return; }\n850 |   const fileId = await resolveFileId(fileIdOrUrl);\n851 |   const copy = await copyDoc(fileId);\n852 |   let finalTitle = copy.title;\n                         ^\n",
        coloured: "\x1b[0m\x1b[1m847 |\x1b[0m \n\x1b[0m\x1b[1m848 |\x1b[0m \x1b[0m\x1b[35mexport\x1b[0m \x1b[0m\x1b[35masync\x1b[0m \x1b[0m\x1b[35mfunction\x1b[0m cmdDocsCopy(fileIdOrUrl: \x1b[0m\x1b[34mstring\x1b[0m, opts: { title?: \x1b[0m\x1b[34mstring\x1b[0m } = {}) {\n\x1b[0m\x1b[1m849 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (!fileIdOrUrl) { console\x1b[0m\x1b[3m\x1b[1m.log\x1b[0m(\x1b[0m\x1b[32m\"Usage: qqdocs cp <file-id-or-url-or-filename> [--title <new-title>]\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m \x1b[0m\x1b[35mreturn\x1b[0m\x1b[0m\x1b[2m;\x1b[0m }\n\x1b[0m\x1b[1m850 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileId = \x1b[0m\x1b[35mawait\x1b[0m resolveFileId(fileIdOrUrl)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m851 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m copy = \x1b[0m\x1b[35mawait\x1b[0m copyDoc(fileId)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m852 |\x1b[0m   \x1b[0m\x1b[35mlet\x1b[0m finalTitle = copy.title\x1b[0m\x1b[2m;\x1b[0m\n                         \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "849 |   if (!fileIdOrUrl) { console.log(\"Usage: qqdocs cp <file-id-or-url-or-filename> [--title <new-title>]\"); return; }\n850 |   const fileId = await resolveFileId(fileIdOrUrl);\n851 |   const copy = await copyDoc(fileId);\n852 |   let finalTitle = copy.title;\n853 |   if (opts.title && opts.title !== copy.title) {\n854 |     const renamed = await renameDoc(copy.id, opts.title);\n                                                             ^\n",
        coloured: "\x1b[0m\x1b[1m849 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (!fileIdOrUrl) { console\x1b[0m\x1b[3m\x1b[1m.log\x1b[0m(\x1b[0m\x1b[32m\"Usage: qqdocs cp <file-id-or-url-or-filename> [--title <new-title>]\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m \x1b[0m\x1b[35mreturn\x1b[0m\x1b[0m\x1b[2m;\x1b[0m }\n\x1b[0m\x1b[1m850 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileId = \x1b[0m\x1b[35mawait\x1b[0m resolveFileId(fileIdOrUrl)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m851 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m copy = \x1b[0m\x1b[35mawait\x1b[0m copyDoc(fileId)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m852 |\x1b[0m   \x1b[0m\x1b[35mlet\x1b[0m finalTitle = copy.title\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m853 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (opts.title && opts.title !== copy.title) {\n\x1b[0m\x1b[1m854 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m renamed = \x1b[0m\x1b[35mawait\x1b[0m renameDoc(copy.id, opts.title)\x1b[0m\x1b[2m;\x1b[0m\n                                                             \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "956 |     return;\n957 |   }\n958 |   const type = (opts.type ?? \"smartcanvas\") as CreateType;\n959 |   const requestedPermission = opts.perm ? parseCreateDocPermissionPolicy(opts.perm) : 0;\n960 |   const result = await createDoc(title, type, { content: opts.content, contentFormat: opts.format });\n961 |   const checkCommand = formatGetDocPermissionCommand(result.file_id);\n                                                           ^\n",
        coloured: "\x1b[0m\x1b[1m956 |\x1b[0m     \x1b[0m\x1b[35mreturn\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m957 |\x1b[0m   }\n\x1b[0m\x1b[1m958 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m \x1b[0m\x1b[34mtype\x1b[0m = (\x1b[0m\x1b[1m\x1b[34mopts\x1b[0m.\x1b[0m\x1b[34mtype\x1b[0m ?? \x1b[0m\x1b[32m\"smartcanvas\"\x1b[0m) \x1b[0m\x1b[34mas\x1b[0m CreateType\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m959 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m requestedPermission = opts.perm ? parseCreateDocPermissionPolicy(opts.perm) : \x1b[0m\x1b[33m0\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m960 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m result = \x1b[0m\x1b[35mawait\x1b[0m createDoc(title, \x1b[0m\x1b[34mtype\x1b[0m, { content: opts.content, contentFormat: opts.format })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m961 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m checkCommand = formatGetDocPermissionCommand(result.file_id)\x1b[0m\x1b[2m;\x1b[0m\n                                                           \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "982 |   mermaid: string,\n983 |   opts: { perm?: string } = {},\n984 | ) {\n985 |   const result = await docs(\"create_flowchart_by_mermaid\", { title, mermaid });\n986 |   const url = result.url as string;\n987 |   const fileId = result.file_id as string;\n                       ^\n",
        coloured: "\x1b[0m\x1b[1m982 |\x1b[0m   mermaid: \x1b[0m\x1b[34mstring\x1b[0m,\n\x1b[0m\x1b[1m983 |\x1b[0m   opts: { perm?: \x1b[0m\x1b[34mstring\x1b[0m } = {},\n\x1b[0m\x1b[1m984 |\x1b[0m ) {\n\x1b[0m\x1b[1m985 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m result = \x1b[0m\x1b[35mawait\x1b[0m docs(\x1b[0m\x1b[32m\"create_flowchart_by_mermaid\"\x1b[0m, { title, mermaid })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m986 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m url = result.url \x1b[0m\x1b[34mas\x1b[0m \x1b[0m\x1b[34mstring\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m987 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m fileId = result.file_id \x1b[0m\x1b[34mas\x1b[0m \x1b[0m\x1b[34mstring\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n                       \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1024 |     const content = (await readLocalFile(filePath)).toString(\"utf8\");\n1025 |     const result = await createDoc(displayTitle, \"smartcanvas\", {\n1026 |       content,\n1027 |       contentFormat: strategy.contentFormat,\n1028 |     });\n1029 |     fileId = result.file_id;\n                    ^\n",
        coloured: "\x1b[0m\x1b[1m1024 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m content = (\x1b[0m\x1b[35mawait\x1b[0m readLocalFile(filePath))\x1b[0m\x1b[3m\x1b[1m.toString\x1b[0m(\x1b[0m\x1b[32m\"utf8\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1025 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m result = \x1b[0m\x1b[35mawait\x1b[0m createDoc(displayTitle, \x1b[0m\x1b[32m\"smartcanvas\"\x1b[0m, {\n\x1b[0m\x1b[1m1026 |\x1b[0m       content,\n\x1b[0m\x1b[1m1027 |\x1b[0m       contentFormat: strategy.contentFormat,\n\x1b[0m\x1b[1m1028 |\x1b[0m     })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1029 |\x1b[0m     fileId = result.file_id\x1b[0m\x1b[2m;\x1b[0m\n                    \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1040 |     });\n1041 |     fileId = imported.file_id;\n1042 |     url = imported.file_url ?? \"\";\n1043 |     displayTitle = imported.file_name ?? displayTitle;\n1044 |     if (opts.title && opts.title !== imported.file_name) {\n1045 |       const renamed = await renameDoc(imported.file_id, opts.title);\n                                                                         ^\n",
        coloured: "\x1b[0m\x1b[1m1040 |\x1b[0m     })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1041 |\x1b[0m     fileId = imported.file_id\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1042 |\x1b[0m     url = imported.file_url ?? \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1043 |\x1b[0m     displayTitle = imported.file_name ?? displayTitle\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1044 |\x1b[0m     \x1b[0m\x1b[35mif\x1b[0m (opts.title && opts.title !== imported.file_name) {\n\x1b[0m\x1b[1m1045 |\x1b[0m       \x1b[0m\x1b[35mconst\x1b[0m renamed = \x1b[0m\x1b[35mawait\x1b[0m renameDoc(imported.file_id, opts.title)\x1b[0m\x1b[2m;\x1b[0m\n                                                                         \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1398 | export function parseCreateDocPermissionPolicy(input: string | number): CreateDocPermissionPolicy {\n1399 |   const value = `${input}`.trim().toLowerCase();\n1400 |   if ([\"private\", \"owner\", \"me\", \"default\"].includes(value)) return 0;\n1401 |   if ([\"link-read\", \"read\", \"view\", \"viewer\", \"readonly\", \"read-only\"].includes(value)) return 2;\n1402 |   if ([\"link-edit\", \"edit\", \"write\", \"editor\", \"editable\", \"readwrite\", \"read-write\"].includes(value)) return 3;\n1403 |   throw new Error('Unsupported create permission. Use \"private\", \"link-read\", or \"link-edit\".');\n                   ^\n",
        coloured: "\x1b[0m\x1b[1m1398 |\x1b[0m \x1b[0m\x1b[35mexport\x1b[0m \x1b[0m\x1b[35mfunction\x1b[0m parseCreateDocPermissionPolicy(input: \x1b[0m\x1b[34mstring\x1b[0m | \x1b[0m\x1b[34mnumber\x1b[0m): CreateDocPermissionPolicy {\n\x1b[0m\x1b[1m1399 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m value = \x1b[0m\x1b[32m`\x1b[0m${input}\x1b[0m\x1b[32m`\x1b[0m\x1b[0m\x1b[3m\x1b[1m.trim\x1b[0m()\x1b[0m\x1b[3m\x1b[1m.toLowerCase\x1b[0m()\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1400 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m ([\x1b[0m\x1b[32m\"private\"\x1b[0m, \x1b[0m\x1b[32m\"owner\"\x1b[0m, \x1b[0m\x1b[32m\"me\"\x1b[0m, \x1b[0m\x1b[32m\"default\"\x1b[0m]\x1b[0m\x1b[3m\x1b[1m.includes\x1b[0m(value)) \x1b[0m\x1b[35mreturn\x1b[0m \x1b[0m\x1b[33m0\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1401 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m ([\x1b[0m\x1b[32m\"link-read\"\x1b[0m, \x1b[0m\x1b[32m\"read\"\x1b[0m, \x1b[0m\x1b[32m\"view\"\x1b[0m, \x1b[0m\x1b[32m\"viewer\"\x1b[0m, \x1b[0m\x1b[32m\"readonly\"\x1b[0m, \x1b[0m\x1b[32m\"read-only\"\x1b[0m]\x1b[0m\x1b[3m\x1b[1m.includes\x1b[0m(value)) \x1b[0m\x1b[35mreturn\x1b[0m \x1b[0m\x1b[33m2\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1402 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m ([\x1b[0m\x1b[32m\"link-edit\"\x1b[0m, \x1b[0m\x1b[32m\"edit\"\x1b[0m, \x1b[0m\x1b[32m\"write\"\x1b[0m, \x1b[0m\x1b[32m\"editor\"\x1b[0m, \x1b[0m\x1b[32m\"editable\"\x1b[0m, \x1b[0m\x1b[32m\"readwrite\"\x1b[0m, \x1b[0m\x1b[32m\"read-write\"\x1b[0m]\x1b[0m\x1b[3m\x1b[1m.includes\x1b[0m(value)) \x1b[0m\x1b[35mreturn\x1b[0m \x1b[0m\x1b[33m3\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1403 |\x1b[0m   \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m'Unsupported create permission. Use \"private\", \"link-read\", or \"link-edit\".'\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                   \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1465 |     if (index < blocks.length - 1) console.log(\"\");\n1466 |   }\n1467 | }\n1468 | \n1469 | function printCreateNodeResult(result: Record<string, unknown>) {\n1470 |   const node = (result.node_info ?? null) as SpaceNode | null;\n                       ^\n",
        coloured: "\x1b[0m\x1b[1m1465 |\x1b[0m     \x1b[0m\x1b[35mif\x1b[0m (index \x1b[0m<\x1b[0m blocks.length - \x1b[0m\x1b[33m1\x1b[0m) console\x1b[0m\x1b[3m\x1b[1m.log\x1b[0m(\x1b[0m\x1b[32m\"\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1466 |\x1b[0m   }\n\x1b[0m\x1b[1m1467 |\x1b[0m }\n\x1b[0m\x1b[1m1468 |\x1b[0m \n\x1b[0m\x1b[1m1469 |\x1b[0m \x1b[0m\x1b[35mfunction\x1b[0m printCreateNodeResult(result: Record\x1b[0m<\x1b[0m\x1b[0m\x1b[34mstring\x1b[0m, \x1b[0m\x1b[34munknown\x1b[0m>) {\n\x1b[0m\x1b[1m1470 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m node = (result.node_info ?? \x1b[0m\x1b[33mnull\x1b[0m) \x1b[0m\x1b[34mas\x1b[0m SpaceNode | \x1b[0m\x1b[33mnull\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n                       \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1479 |     trace_id: result.trace_id,\n1480 |   });\n1481 | }\n1482 | \n1483 | function summarizeText(text: string, maxLength = 100): string {\n1484 |   const normalized = text.replace(/\\s+/g, \" \").trim();\n                                 ^\n",
        coloured: "\x1b[0m\x1b[1m1479 |\x1b[0m     trace_id: result.trace_id,\n\x1b[0m\x1b[1m1480 |\x1b[0m   })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1481 |\x1b[0m }\n\x1b[0m\x1b[1m1482 |\x1b[0m \n\x1b[0m\x1b[1m1483 |\x1b[0m \x1b[0m\x1b[35mfunction\x1b[0m summarizeText(text: \x1b[0m\x1b[34mstring\x1b[0m, maxLength = \x1b[0m\x1b[33m100\x1b[0m): \x1b[0m\x1b[34mstring\x1b[0m {\n\x1b[0m\x1b[1m1484 |\x1b[0m   \x1b[0m\x1b[35mconst\x1b[0m normalized = text\x1b[0m\x1b[3m\x1b[1m.replace\x1b[0m(/\\s+/g, \x1b[0m\x1b[32m\" \"\x1b[0m)\x1b[0m\x1b[3m\x1b[1m.trim\x1b[0m()\x1b[0m\x1b[2m;\x1b[0m\n                                 \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1492 |     body: bytes,\n1493 |   });\n1494 |   if (!res.ok) {\n1495 |     const body = await res.text().catch(() => \"\");\n1496 |     const suffix = body ? `: ${summarizeText(body, 160)}` : \"\";\n1497 |     throw new Error(`Import upload failed with ${res.status} ${res.statusText}${suffix}`);\n                     ^\n",
        coloured: "\x1b[0m\x1b[1m1492 |\x1b[0m     body: bytes,\n\x1b[0m\x1b[1m1493 |\x1b[0m   })\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1494 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (!res.ok) {\n\x1b[0m\x1b[1m1495 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m body = \x1b[0m\x1b[35mawait\x1b[0m res\x1b[0m\x1b[3m\x1b[1m.text\x1b[0m()\x1b[0m\x1b[3m\x1b[1m.catch\x1b[0m(() => \x1b[0m\x1b[32m\"\"\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1496 |\x1b[0m     \x1b[0m\x1b[35mconst\x1b[0m suffix = body ? \x1b[0m\x1b[32m`: \x1b[0m${summarizeText(body, \x1b[0m\x1b[33m160\x1b[0m)}\x1b[0m\x1b[32m`\x1b[0m : \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1497 |\x1b[0m     \x1b[0m\x1b[35mthrow\x1b[0m \x1b[0m\x1b[35mnew\x1b[0m \x1b[0m\x1b[1mError\x1b[0m(\x1b[0m\x1b[32m`Import upload failed with \x1b[0m${res.status}\x1b[0m\x1b[32m \x1b[0m${res.statusText}\x1b[0m\x1b[32m\x1b[0m${suffix}\x1b[0m\x1b[32m`\x1b[0m)\x1b[0m\x1b[2m;\x1b[0m\n                     \x1b[31m\x1b[1m^\x1b[0m\n",
    },
    Excerpt {
        plain: "1505 |   if (isTTY) return `\\x1b]8;;${url}\\x1b\\\\${text}\\x1b]8;;\\x1b\\\\`;\n1506 |   return `[${text}](${url})`;\n1507 | }\n1508 | \n1509 | function printObject(obj: Record<string, unknown>) {\n1510 |   for (const [k, v] of Object.entries(obj)) {\n                                     ^\n",
        coloured: "\x1b[0m\x1b[1m1505 |\x1b[0m   \x1b[0m\x1b[35mif\x1b[0m (isTTY) \x1b[0m\x1b[35mreturn\x1b[0m \x1b[0m\x1b[32m`\\x1b]8;;\x1b[0m${url}\x1b[0m\x1b[32m\\x1b\\\\\x1b[0m${text}\x1b[0m\x1b[32m\\x1b]8;;\\x1b\\\\`\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1506 |\x1b[0m   \x1b[0m\x1b[35mreturn\x1b[0m \x1b[0m\x1b[32m`[\x1b[0m${text}\x1b[0m\x1b[32m](\x1b[0m${url}\x1b[0m\x1b[32m)`\x1b[0m\x1b[0m\x1b[2m;\x1b[0m\n\x1b[0m\x1b[1m1507 |\x1b[0m }\n\x1b[0m\x1b[1m1508 |\x1b[0m \n\x1b[0m\x1b[1m1509 |\x1b[0m \x1b[0m\x1b[35mfunction\x1b[0m printObject(obj: Record\x1b[0m<\x1b[0m\x1b[0m\x1b[34mstring\x1b[0m, \x1b[0m\x1b[34munknown\x1b[0m>) {\n\x1b[0m\x1b[1m1510 |\x1b[0m   \x1b[0m\x1b[35mfor\x1b[0m (\x1b[0m\x1b[35mconst\x1b[0m [k, v] of Object\x1b[0m\x1b[3m\x1b[1m.entries\x1b[0m(obj)) {\n                                     \x1b[31m\x1b[1m^\x1b[0m\n",
    },
];

/// What bun says when it gives up on a silent connection.
pub static SILENT: Excerpt = Excerpt {
    plain: "DOMException {\n  stack: \"\",\n  code: 23,\n  name: \"TimeoutError\",\n  message: \"The operation timed out.\",\n  INDEX_SIZE_ERR: 1,\n  DOMSTRING_SIZE_ERR: 2,\n  HIERARCHY_REQUEST_ERR: 3,\n  WRONG_DOCUMENT_ERR: 4,\n  INVALID_CHARACTER_ERR: 5,\n  NO_DATA_ALLOWED_ERR: 6,\n  NO_MODIFICATION_ALLOWED_ERR: 7,\n  NOT_FOUND_ERR: 8,\n  NOT_SUPPORTED_ERR: 9,\n  INUSE_ATTRIBUTE_ERR: 10,\n  INVALID_STATE_ERR: 11,\n  SYNTAX_ERR: 12,\n  INVALID_MODIFICATION_ERR: 13,\n  NAMESPACE_ERR: 14,\n  INVALID_ACCESS_ERR: 15,\n  VALIDATION_ERR: 16,\n  TYPE_MISMATCH_ERR: 17,\n  SECURITY_ERR: 18,\n  NETWORK_ERR: 19,\n  ABORT_ERR: 20,\n  URL_MISMATCH_ERR: 21,\n  QUOTA_EXCEEDED_ERR: 22,\n  TIMEOUT_ERR: 23,\n  INVALID_NODE_TYPE_ERR: 24,\n  DATA_CLONE_ERR: 25,\n  toString: [Function: toString],\n}\n",
    coloured: "DOMException {\n  \x1b[0mstack\x1b[2m:\x1b[0m \x1b[0m\x1b[32m\"\"\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mcode\x1b[2m:\x1b[0m \x1b[0m\x1b[33m23\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mname\x1b[2m:\x1b[0m \x1b[0m\x1b[32m\x1b[0m\x1b[32m\"TimeoutError\"\x1b[0m\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mmessage\x1b[2m:\x1b[0m \x1b[0m\x1b[32m\x1b[0m\x1b[32m\"The operation timed out.\"\x1b[0m\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINDEX_SIZE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m1\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mDOMSTRING_SIZE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m2\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mHIERARCHY_REQUEST_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m3\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mWRONG_DOCUMENT_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m4\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINVALID_CHARACTER_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m5\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mNO_DATA_ALLOWED_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m6\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mNO_MODIFICATION_ALLOWED_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m7\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mNOT_FOUND_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m8\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mNOT_SUPPORTED_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m9\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINUSE_ATTRIBUTE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m10\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINVALID_STATE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m11\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mSYNTAX_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m12\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINVALID_MODIFICATION_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m13\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mNAMESPACE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m14\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINVALID_ACCESS_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m15\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mVALIDATION_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m16\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mTYPE_MISMATCH_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m17\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mSECURITY_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m18\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mNETWORK_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m19\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mABORT_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m20\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mURL_MISMATCH_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m21\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mQUOTA_EXCEEDED_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m22\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mTIMEOUT_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m23\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mINVALID_NODE_TYPE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m24\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mDATA_CLONE_ERR\x1b[2m:\x1b[0m \x1b[0m\x1b[33m25\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n  \x1b[0mtoString\x1b[2m:\x1b[0m \x1b[36m[Function: toString]\x1b[0m\x1b[0m\x1b[2m,\x1b[0m\n}\n",
};

pub static FAILURES: &[Failure] = &[
    Failure { command: "raw", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "raw", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "raw", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "raw", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "raw", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "raw", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "raw", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "raw", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdRaw", "src/index.ts", 1125, 24)] },
    Failure { command: "raw", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdRaw", "src/index.ts", 1125, 24)] },
    Failure { command: "raw", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "rename", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "rename", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsRename", "src/index.ts", 844, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsRename", "src/index.ts", 844, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "rename", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.title')"), excerpt: 11, frames: &[("cmdDocsRename", "src/index.ts", 845, 41)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "cp", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "cp", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCopy", "src/index.ts", 851, 22)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCopy", "src/index.ts", 851, 22)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'copy.title')"), excerpt: 12, frames: &[("cmdDocsCopy", "src/index.ts", 852, 20)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 2, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "cp", call: 2, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "cp", call: 2, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCopy", "src/index.ts", 854, 27)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCopy", "src/index.ts", 854, 27)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "cp", call: 2, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating '(await renameDoc(copy.id, opts.title)).title')"), excerpt: 13, frames: &[("cmdDocsCopy", "src/index.ts", 854, 56)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "delete", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "delete", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "delete", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsDelete", "src/index.ts", 932, 24)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsDelete", "src/index.ts", 932, 24)] },
    Failure { command: "delete", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1025, 26)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1025, 26)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.file_id')"), excerpt: 16, frames: &[("cmdDocsImport", "src/index.ts", 1029, 14)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1051, 11)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1051, 11)] },
    Failure { command: "import-canvas", call: 2, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async importLocalFile", "src/index.ts", 435, 26), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async importLocalFile", "src/index.ts", 435, 26), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'prepared.upload_url')"), excerpt: 9, frames: &[("importLocalFile", "src/index.ts", 437, 27), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 2, kind: FaultKind::Http, error: "error", message: None, excerpt: 21, frames: &[("uploadImportBytes", "src/index.ts", 1497, 15), ("async importLocalFile", "src/index.ts", 437, 9), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 2, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async uploadImportBytes", "src/index.ts", 1490, 21), ("async importLocalFile", "src/index.ts", 437, 9), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 3, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 3, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 3, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 3, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 3, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 3, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import", call: 3, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import", call: 3, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async importLocalFile", "src/index.ts", 439, 25), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 3, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async importLocalFile", "src/index.ts", 439, 25), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 3, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 3, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'started.task_id')"), excerpt: 10, frames: &[("importLocalFile", "src/index.ts", 446, 40), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 4, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 4, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 4, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 4, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 4, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 4, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import", call: 4, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import", call: 4, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async waitForImport", "src/index.ts", 408, 28), ("async importLocalFile", "src/index.ts", 446, 26), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 4, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async waitForImport", "src/index.ts", 408, 28), ("async importLocalFile", "src/index.ts", 446, 26), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 4, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 4, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'progress.progress')"), excerpt: 7, frames: &[("waitForImport", "src/index.ts", 409, 9), ("async importLocalFile", "src/index.ts", 446, 26), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
    Failure { command: "import", call: 5, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 5, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 5, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 5, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 5, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 5, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import", call: 5, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import", call: 5, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1045, 29)] },
    Failure { command: "import", call: 5, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1045, 29)] },
    Failure { command: "import", call: 5, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 5, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating '(await renameDoc(imported.file_id, opts.title)).title')"), excerpt: 17, frames: &[("cmdDocsImport", "src/index.ts", 1045, 67)] },
    Failure { command: "import", call: 6, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 6, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 6, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "import", call: 6, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 6, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "import", call: 6, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "import", call: 6, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "import", call: 6, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1051, 11)] },
    Failure { command: "import", call: 6, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsImport", "src/index.ts", 1051, 11)] },
    Failure { command: "import", call: 6, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsSetPermission", "src/index.ts", 1100, 28)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsSetPermission", "src/index.ts", 1100, 28)] },
    Failure { command: "perm-set", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceCreate", "src/index.ts", 1151, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceCreate", "src/index.ts", 1151, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-create", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("Object.entries requires that input parameter not be null or undefined"), excerpt: 22, frames: &[("printObject", "src/index.ts", 1510, 31), ("cmdSpaceCreate", "src/index.ts", 1152, 3)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceMkdir", "src/index.ts", 1172, 24)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceMkdir", "src/index.ts", 1172, 24)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdir", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.node_info')"), excerpt: 19, frames: &[("printCreateNodeResult", "src/index.ts", 1470, 17), ("cmdSpaceMkdir", "src/index.ts", 1173, 3)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceMkdoc", "src/index.ts", 1185, 24)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceMkdoc", "src/index.ts", 1185, 24)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-mkdoc", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.node_info')"), excerpt: 19, frames: &[("printCreateNodeResult", "src/index.ts", 1470, 17), ("cmdSpaceMkdoc", "src/index.ts", 1186, 3)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceLink", "src/index.ts", 1199, 24)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceLink", "src/index.ts", 1199, 24)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-link", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.node_info')"), excerpt: 19, frames: &[("printCreateNodeResult", "src/index.ts", 1470, 17), ("cmdSpaceLink", "src/index.ts", 1200, 3)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceRm", "src/index.ts", 1208, 24)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceRm", "src/index.ts", 1208, 24)] },
    Failure { command: "space-rm", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceMove", "src/index.ts", 1223, 24)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdSpaceMove", "src/index.ts", 1223, 24)] },
    Failure { command: "space-move", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdCanvasEdit", "src/index.ts", 1266, 24)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdCanvasEdit", "src/index.ts", 1266, 24)] },
    Failure { command: "canvas-edit", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 985, 24), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("Cannot destructure property 'url' from null or undefined value"), excerpt: 15, frames: &[("cmdFlowchart", "src/index.ts", 987, 18), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 993, 29), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdFlowchart", "src/index.ts", 993, 29), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "flowchart", call: 2, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "create", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "create", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "create", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "create", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCreate", "src/index.ts", 960, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCreate", "src/index.ts", 960, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.file_id')"), excerpt: 14, frames: &[("cmdDocsCreate", "src/index.ts", 961, 54)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Http, error: "error", message: None, excerpt: 2, frames: &[("mcpRequest", "src/index.ts", 114, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Shape, error: "error", message: None, excerpt: 3, frames: &[("mcpRequest", "src/index.ts", 118, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Rpc, error: "error", message: None, excerpt: 4, frames: &[("mcpRequest", "src/index.ts", 122, 15), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::NoResult, error: "TypeError", message: Some("undefined is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::NullResult, error: "TypeError", message: Some("null is not an object (evaluating 'j.structuredContent')"), excerpt: 5, frames: &[("mcpCall", "src/index.ts", 131, 7)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Text, error: "error", message: None, excerpt: 6, frames: &[("mcpCall", "src/index.ts", 137, 15)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::NotText, error: "TypeError", message: Some("text.replace is not a function. (In 'text.replace(/\\s+/g, \" \")', 'text.replace' is undefined)"), excerpt: 20, frames: &[("summarizeText", "src/index.ts", 1484, 27), ("mcpCall", "src/index.ts", 137, 82)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Dropped, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 0, frames: &[("async fetchWithRetry", "src/index.ts", 73, 25), ("async mcpRequest", "src/index.ts", 99, 21), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCreate", "src/index.ts", 960, 24)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Cut, error: "TypeError", message: Some("ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()"), excerpt: 1, frames: &[("async mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24), ("async cmdDocsCreate", "src/index.ts", 960, 24)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Garbled, error: "TypeError", message: None, excerpt: 1, frames: &[("mcpRequest", "src/index.ts", 109, 26), ("async mcpCall", "src/index.ts", 128, 24)] },
    Failure { command: "create-canvas", call: 1, kind: FaultKind::Null, error: "TypeError", message: Some("null is not an object (evaluating 'result.file_id')"), excerpt: 14, frames: &[("cmdDocsCreate", "src/index.ts", 961, 54)] },
    Failure { command: "flowchart", call: 0, kind: FaultKind::BadPolicy, error: "error", message: Some("Unsupported create permission. Use \"private\", \"link-read\", or \"link-edit\"."), excerpt: 18, frames: &[("parseCreateDocPermissionPolicy", "src/index.ts", 1403, 13), ("cmdFlowchart", "src/index.ts", 992, 20), ("async <anonymous>", "bin/qqdocs.ts", 225, 13)] },
    Failure { command: "import", call: 0, kind: FaultKind::TimedOut, error: "error", message: None, excerpt: 8, frames: &[("waitForImport", "src/index.ts", 415, 17), ("async importLocalFile", "src/index.ts", 446, 26), ("async cmdDocsImport", "src/index.ts", 1034, 28)] },
];

pub static HELP: &[Help] = &[
    Help { locale: "en", page: "", text: r#"qqdocs <command> [options]

Commands:
  qqdocs tools [pattern]       List live Tencent Docs MCP tools
  qqdocs raw <tool>            Call a raw Tencent Docs MCP tool
  qqdocs ls [folder]           List recently viewed documents, or folder
                               contents when a folder ID is given[aliases: list]
  qqdocs search <query>        Search documents by keyword
  qqdocs read <ref>            Read document content
  qqdocs rename <ref> <title>  Rename a document                   [aliases: mv]
  qqdocs open <ref>            Open a document in the default browser
  qqdocs cp <ref>              Copy a document                   [aliases: copy]
  qqdocs delete <ref>          Dry-run document delete; prints required
                               --confirm=<4-digit-code>, then deletes when
                               provided                            [aliases: rm]
  qqdocs info <ref>            Show document metadata
  qqdocs import <path>         Import a local file or create a doc from Markdown
                                                               [aliases: upload]
  qqdocs perm                  Permission subcommands: get <ref>; set <ref>
                               <private|link-read|link-edit>
  qqdocs space                 Space management commands
  qqdocs canvas                Smartcanvas commands
  qqdocs flowchart <title>     Create a flowchart/UML/infra diagram from Mermaid
                               syntax
  qqdocs sync                  Cache recent + root folder docs to
                               ~/.qqdocs/cache.json
  qqdocs usage                 Show API call usage and quota progress
  qqdocs create <title>        Create a new document
  qqdocs upgrade               Update qqdocs with the package manager that
                               installed it
  qqdocs completion            Generate shell completion script (source it in
                               your shell rc)

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]

<ref> accepts any of:
  - name   e.g. 'qqdocs-example'  (unique match required — use ID/URL if
  ambiguous)
  - ID     e.g. 'dFzLAbBjFuBr'
  - URL    e.g. 'https://docs.qq.com/aio/DZEZ6TEFiQmpGdUJy'

Note: name segments must be unique — duplicates throw; use ID/URL to
disambiguate."# },
    Help { locale: "en", page: "tools", text: r#"qqdocs tools [pattern]

List live Tencent Docs MCP tools

Positionals:
  pattern                                                               [string]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "raw", text: r#"qqdocs raw <tool>

Call a raw Tencent Docs MCP tool

Positionals:
  tool                                                       [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --json     JSON object arguments                  [string] [default: "{}"]"# },
    Help { locale: "en", page: "ls", text: r#"qqdocs ls [folder]

List recently viewed documents, or folder contents when a folder ID is given

Positionals:
  folder  Folder ID (omit for recent docs, pass 'root' for root folder) [string]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
  -n, --count                                             [number] [default: 20]
  -p, --page                                               [number] [default: 1]
      --json                                          [boolean] [default: false]
  -d, --dates    Fetch and show last-modified dates (extra API calls)
                                                      [boolean] [default: false]"# },
    Help { locale: "en", page: "search", text: r#"qqdocs search <query>

Search documents by keyword

Positionals:
  query                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --json                                          [boolean] [default: false]"# },
    Help { locale: "en", page: "read", text: r#"qqdocs read <ref>

Read document content

Positionals:
  ref                                                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "rename", text: r#"qqdocs rename <ref> <title>

Rename a document

Positionals:
  ref                                                        [string] [required]
  title                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "open", text: r#"qqdocs open <ref>

Open a document in the default browser

Positionals:
  ref                                                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "cp", text: r#"qqdocs cp <ref>

Copy a document

Positionals:
  ref                                                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --title    New title for the copy                                 [string]"# },
    Help { locale: "en", page: "delete", text: r#"qqdocs delete <ref>

Dry-run document delete; prints required --confirm=<4-digit-code>, then deletes
when provided

Positionals:
  ref                                                        [string] [required]

Options:
      --version         Show version number                            [boolean]
  -h, --help            Show help                                      [boolean]
  -c, --confirm, --sha  4-digit code derived from current document content
                                                                        [string]"# },
    Help { locale: "en", page: "info", text: r#"qqdocs info <ref>

Show document metadata

Positionals:
  ref                                                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --json                                          [boolean] [default: false]"# },
    Help { locale: "en", page: "import", text: r#"qqdocs import <path>

Import a local file or create a doc from Markdown

Positionals:
  path  Local file path                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --title    Document title override                                [string]
      --perm     private|link-read|link-edit                            [string]
      --space    Target space ID                                        [string]
      --parent   Target parent node ID inside the space                 [string]
      --poll     Import polling interval in ms          [number] [default: 5000]
      --timeout  Import timeout in ms                 [number] [default: 300000]"# },
    Help { locale: "en", page: "perm", text: r#"qqdocs perm

Permission subcommands: get <ref>; set <ref> <private|link-read|link-edit>

Commands:
  qqdocs perm get <ref>           Get document permission
  qqdocs perm set <ref> <policy>  Set document permission

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "perm get", text: r#"qqdocs perm get <ref>

Get document permission

Positionals:
  ref                                                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "perm set", text: r#"qqdocs perm set <ref> <policy>

Set document permission

Positionals:
  ref                                                        [string] [required]
  policy  private|link-read|link-edit                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "space", text: r#"qqdocs space

Space management commands

Commands:
  qqdocs space list                        List spaces
  qqdocs space create <title>              Create a new space
  qqdocs space ls <space>                  List nodes inside a space
  qqdocs space mkdir <space> <title>       Create a folder inside a space
  qqdocs space mkdoc <space> <title>       Create a document node inside a space
  qqdocs space link <space> <title> <url>  Create a link node inside a space
  qqdocs space rm <space> <node>           Delete a node from a space
  qqdocs space move <ref> <space>          Move a document into a space

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "space list", text: r#"qqdocs space list

List spaces

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
  -p, --page                                               [number] [default: 0]
      --scope                        [string] [choices: "all", "mine", "joined"]
      --order                 [string] [choices: "preview", "edited", "created"]
      --asc                                           [boolean] [default: false]"# },
    Help { locale: "en", page: "space create", text: r#"qqdocs space create <title>

Create a new space

Positionals:
  title                                                      [string] [required]

Options:
      --version      Show version number                               [boolean]
  -h, --help         Show help                                         [boolean]
      --description                                                     [string]"# },
    Help { locale: "en", page: "space ls", text: r#"qqdocs space ls <space>

List nodes inside a space

Positionals:
  space                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --parent   Parent node ID                                         [string]
  -p, --page                                               [number] [default: 0]"# },
    Help { locale: "en", page: "space mkdir", text: r#"qqdocs space mkdir <space> <title>

Create a folder inside a space

Positionals:
  space                                                      [string] [required]
  title                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --parent   Parent node ID                                         [string]
      --before                                        [boolean] [default: false]"# },
    Help { locale: "en", page: "space mkdoc", text: r#"qqdocs space mkdoc <space> <title>

Create a document node inside a space

Positionals:
  space                                                      [string] [required]
  title                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --type  [string] [choices: "smartcanvas", "doc", "sheet", "slide", "mind",
                     "flowchart", "smartsheet", "form"] [default: "smartcanvas"]
      --parent   Parent node ID                                         [string]
      --before                                        [boolean] [default: false]"# },
    Help { locale: "en", page: "space link", text: r#"qqdocs space link <space> <title> <url>

Create a link node inside a space

Positionals:
  space                                                      [string] [required]
  title                                                      [string] [required]
  url                                                        [string] [required]

Options:
      --version      Show version number                               [boolean]
  -h, --help         Show help                                         [boolean]
      --description                                                     [string]
      --parent       Parent node ID                                     [string]
      --before                                        [boolean] [default: false]"# },
    Help { locale: "en", page: "space rm", text: r#"qqdocs space rm <space> <node>

Delete a node from a space

Positionals:
  space                                                      [string] [required]
  node                                                       [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --all      Delete the whole subtree             [boolean] [default: false]"# },
    Help { locale: "en", page: "space move", text: r#"qqdocs space move <ref> <space>

Move a document into a space

Positionals:
  ref                                                        [string] [required]
  space                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --parent   Target parent node ID                                  [string]"# },
    Help { locale: "en", page: "canvas", text: r#"qqdocs canvas

Smartcanvas commands

Commands:
  qqdocs canvas read <ref>           Read smartcanvas content as MDX
  qqdocs canvas find <ref> <query>   Find blocks in a smartcanvas document
  qqdocs canvas edit <ref> <action>  Edit a smartcanvas document

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "canvas read", text: r#"qqdocs canvas read <ref>

Read smartcanvas content as MDX

Positionals:
  ref                                                        [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --page     Page ID                                                [string]
      --size                                                            [number]
      --next     Pagination token                                       [string]
      --all      Follow next_token until the whole document is read
                                                      [boolean] [default: false]"# },
    Help { locale: "en", page: "canvas find", text: r#"qqdocs canvas find <ref> <query>

Find blocks in a smartcanvas document

Positionals:
  ref                                                        [string] [required]
  query                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]"# },
    Help { locale: "en", page: "canvas edit", text: r#"qqdocs canvas edit <ref> <action>

Edit a smartcanvas document

Positionals:
  ref                                                        [string] [required]
  action                                                     [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --id       Target block ID                                        [string]
      --content  MDX content                                            [string]"# },
    Help { locale: "en", page: "flowchart", text: r#"qqdocs flowchart <title>

Create a flowchart/UML/infra diagram from Mermaid syntax

Positionals:
  title                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
  -m, --mermaid  Mermaid syntax string                                  [string]
  -f, --file     Path to .mmd/.mermaid file                             [string]
      --perm     private|link-read|link-edit                            [string]"# },
    Help { locale: "en", page: "usage", text: r#"qqdocs usage

Show API call usage and quota progress

Commands:
  qqdocs usage calibrate  Manually set today's/month's call count and/or tier

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --tier     Override membership tier
                                    [string] [choices: "free", "member", "plus"]"# },
    Help { locale: "en", page: "usage calibrate", text: r#"qqdocs usage calibrate

Manually set today's/month's call count and/or tier

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --tier     Set inferred tier  [string] [choices: "free", "member", "plus"]
      --today    Set today's call count                                 [number]
      --month    Set this month's call count                            [number]"# },
    Help { locale: "en", page: "create", text: r#"qqdocs create <title>

Create a new document

Positionals:
  title                                                      [string] [required]

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --type  [string] [choices: "smartcanvas", "doc", "sheet", "slide", "mind",
                     "flowchart", "smartsheet", "form"] [default: "smartcanvas"]
      --format   smartcanvas content format[string] [choices: "mdx", "markdown"]
      --perm     private|link-read|link-edit                            [string]
      --content  Initial content (MDX or Markdown for smartcanvas)      [string]"# },
    Help { locale: "en", page: "upgrade", text: r#"qqdocs upgrade

Update qqdocs with the package manager that installed it

Options:
      --version  Show version number                                   [boolean]
  -h, --help     Show help                                             [boolean]
      --check    Only say whether a newer version is out               [boolean]
      --to       Version or dist-tag to install (default: latest)       [string]"# },
    Help { locale: "zh_CN", page: "", text: r#"qqdocs <command> [options]

命令：
  qqdocs tools [pattern]       List live Tencent Docs MCP tools
  qqdocs raw <tool>            Call a raw Tencent Docs MCP tool
  qqdocs ls [folder]           List recently viewed documents, or folder
                               contents when a folder ID is given[aliases: list]
  qqdocs search <query>        Search documents by keyword
  qqdocs read <ref>            Read document content
  qqdocs rename <ref> <title>  Rename a document                   [aliases: mv]
  qqdocs open <ref>            Open a document in the default browser
  qqdocs cp <ref>              Copy a document                   [aliases: copy]
  qqdocs delete <ref>          Dry-run document delete; prints required
                               --confirm=<4-digit-code>, then deletes when
                               provided                            [aliases: rm]
  qqdocs info <ref>            Show document metadata
  qqdocs import <path>         Import a local file or create a doc from Markdown
                                                               [aliases: upload]
  qqdocs perm                  Permission subcommands: get <ref>; set <ref>
                               <private|link-read|link-edit>
  qqdocs space                 Space management commands
  qqdocs canvas                Smartcanvas commands
  qqdocs flowchart <title>     Create a flowchart/UML/infra diagram from Mermaid
                               syntax
  qqdocs sync                  Cache recent + root folder docs to
                               ~/.qqdocs/cache.json
  qqdocs usage                 Show API call usage and quota progress
  qqdocs create <title>        Create a new document
  qqdocs upgrade               Update qqdocs with the package manager that
                               installed it
  qqdocs completion            Generate shell completion script (source it in
                               your shell rc)

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]

<ref> accepts any of:
  - name   e.g. 'qqdocs-example'  (unique match required — use ID/URL if
  ambiguous)
  - ID     e.g. 'dFzLAbBjFuBr'
  - URL    e.g. 'https://docs.qq.com/aio/DZEZ6TEFiQmpGdUJy'

Note: name segments must be unique — duplicates throw; use ID/URL to
disambiguate."# },
    Help { locale: "zh_CN", page: "tools", text: r#"qqdocs tools [pattern]

List live Tencent Docs MCP tools

位置：
  pattern                                                               [字符串]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "raw", text: r#"qqdocs raw <tool>

Call a raw Tencent Docs MCP tool

位置：
  tool                                                           [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --json     JSON object arguments                   [字符串] [默认值: "{}"]"# },
    Help { locale: "zh_CN", page: "ls", text: r#"qqdocs ls [folder]

List recently viewed documents, or folder contents when a folder ID is given

位置：
  folder  Folder ID (omit for recent docs, pass 'root' for root folder) [字符串]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
  -n, --count                                                [数字] [默认值: 20]
  -p, --page                                                  [数字] [默认值: 1]
      --json                                              [布尔] [默认值: false]
  -d, --dates    Fetch and show last-modified dates (extra API calls)
                                                          [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "search", text: r#"qqdocs search <query>

Search documents by keyword

位置：
  query                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --json                                              [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "read", text: r#"qqdocs read <ref>

Read document content

位置：
  ref                                                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "rename", text: r#"qqdocs rename <ref> <title>

Rename a document

位置：
  ref                                                            [字符串] [必需]
  title                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "open", text: r#"qqdocs open <ref>

Open a document in the default browser

位置：
  ref                                                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "cp", text: r#"qqdocs cp <ref>

Copy a document

位置：
  ref                                                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --title    New title for the copy                                 [字符串]"# },
    Help { locale: "zh_CN", page: "delete", text: r#"qqdocs delete <ref>

Dry-run document delete; prints required --confirm=<4-digit-code>, then deletes
when provided

位置：
  ref                                                            [字符串] [必需]

选项：
      --version         显示版本号                                        [布尔]
  -h, --help            显示帮助信息                                      [布尔]
  -c, --confirm, --sha  4-digit code derived from current document content
                                                                        [字符串]"# },
    Help { locale: "zh_CN", page: "info", text: r#"qqdocs info <ref>

Show document metadata

位置：
  ref                                                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --json                                              [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "import", text: r#"qqdocs import <path>

Import a local file or create a doc from Markdown

位置：
  path  Local file path                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --title    Document title override                                [字符串]
      --perm     private|link-read|link-edit                            [字符串]
      --space    Target space ID                                        [字符串]
      --parent   Target parent node ID inside the space                 [字符串]
      --poll     Import polling interval in ms             [数字] [默认值: 5000]
      --timeout  Import timeout in ms                    [数字] [默认值: 300000]"# },
    Help { locale: "zh_CN", page: "perm", text: r#"qqdocs perm

Permission subcommands: get <ref>; set <ref> <private|link-read|link-edit>

命令：
  qqdocs perm get <ref>           Get document permission
  qqdocs perm set <ref> <policy>  Set document permission

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "perm get", text: r#"qqdocs perm get <ref>

Get document permission

位置：
  ref                                                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "perm set", text: r#"qqdocs perm set <ref> <policy>

Set document permission

位置：
  ref                                                            [字符串] [必需]
  policy  private|link-read|link-edit                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "space", text: r#"qqdocs space

Space management commands

命令：
  qqdocs space list                        List spaces
  qqdocs space create <title>              Create a new space
  qqdocs space ls <space>                  List nodes inside a space
  qqdocs space mkdir <space> <title>       Create a folder inside a space
  qqdocs space mkdoc <space> <title>       Create a document node inside a space
  qqdocs space link <space> <title> <url>  Create a link node inside a space
  qqdocs space rm <space> <node>           Delete a node from a space
  qqdocs space move <ref> <space>          Move a document into a space

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "space list", text: r#"qqdocs space list

List spaces

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
  -p, --page                                                  [数字] [默认值: 0]
      --scope                         [字符串] [可选值: "all", "mine", "joined"]
      --order                  [字符串] [可选值: "preview", "edited", "created"]
      --asc                                               [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "space create", text: r#"qqdocs space create <title>

Create a new space

位置：
  title                                                          [字符串] [必需]

选项：
      --version      显示版本号                                           [布尔]
  -h, --help         显示帮助信息                                         [布尔]
      --description                                                     [字符串]"# },
    Help { locale: "zh_CN", page: "space ls", text: r#"qqdocs space ls <space>

List nodes inside a space

位置：
  space                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --parent   Parent node ID                                         [字符串]
  -p, --page                                                  [数字] [默认值: 0]"# },
    Help { locale: "zh_CN", page: "space mkdir", text: r#"qqdocs space mkdir <space> <title>

Create a folder inside a space

位置：
  space                                                          [字符串] [必需]
  title                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --parent   Parent node ID                                         [字符串]
      --before                                            [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "space mkdoc", text: r#"qqdocs space mkdoc <space> <title>

Create a document node inside a space

位置：
  space                                                          [字符串] [必需]
  title                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --type
  [字符串] [可选值: "smartcanvas", "doc", "sheet", "slide", "mind", "flowchart",
                                   "smartsheet", "form"] [默认值: "smartcanvas"]
      --parent   Parent node ID                                         [字符串]
      --before                                            [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "space link", text: r#"qqdocs space link <space> <title> <url>

Create a link node inside a space

位置：
  space                                                          [字符串] [必需]
  title                                                          [字符串] [必需]
  url                                                            [字符串] [必需]

选项：
      --version      显示版本号                                           [布尔]
  -h, --help         显示帮助信息                                         [布尔]
      --description                                                     [字符串]
      --parent       Parent node ID                                     [字符串]
      --before                                            [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "space rm", text: r#"qqdocs space rm <space> <node>

Delete a node from a space

位置：
  space                                                          [字符串] [必需]
  node                                                           [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --all      Delete the whole subtree                 [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "space move", text: r#"qqdocs space move <ref> <space>

Move a document into a space

位置：
  ref                                                            [字符串] [必需]
  space                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --parent   Target parent node ID                                  [字符串]"# },
    Help { locale: "zh_CN", page: "canvas", text: r#"qqdocs canvas

Smartcanvas commands

命令：
  qqdocs canvas read <ref>           Read smartcanvas content as MDX
  qqdocs canvas find <ref> <query>   Find blocks in a smartcanvas document
  qqdocs canvas edit <ref> <action>  Edit a smartcanvas document

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "canvas read", text: r#"qqdocs canvas read <ref>

Read smartcanvas content as MDX

位置：
  ref                                                            [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --page     Page ID                                                [字符串]
      --size                                                              [数字]
      --next     Pagination token                                       [字符串]
      --all      Follow next_token until the whole document is read
                                                          [布尔] [默认值: false]"# },
    Help { locale: "zh_CN", page: "canvas find", text: r#"qqdocs canvas find <ref> <query>

Find blocks in a smartcanvas document

位置：
  ref                                                            [字符串] [必需]
  query                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]"# },
    Help { locale: "zh_CN", page: "canvas edit", text: r#"qqdocs canvas edit <ref> <action>

Edit a smartcanvas document

位置：
  ref                                                            [字符串] [必需]
  action                                                         [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --id       Target block ID                                        [字符串]
      --content  MDX content                                            [字符串]"# },
    Help { locale: "zh_CN", page: "flowchart", text: r#"qqdocs flowchart <title>

Create a flowchart/UML/infra diagram from Mermaid syntax

位置：
  title                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
  -m, --mermaid  Mermaid syntax string                                  [字符串]
  -f, --file     Path to .mmd/.mermaid file                             [字符串]
      --perm     private|link-read|link-edit                            [字符串]"# },
    Help { locale: "zh_CN", page: "usage", text: r#"qqdocs usage

Show API call usage and quota progress

命令：
  qqdocs usage calibrate  Manually set today's/month's call count and/or tier

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --tier     Override membership tier
                                     [字符串] [可选值: "free", "member", "plus"]"# },
    Help { locale: "zh_CN", page: "usage calibrate", text: r#"qqdocs usage calibrate

Manually set today's/month's call count and/or tier

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --tier     Set inferred tier   [字符串] [可选值: "free", "member", "plus"]
      --today    Set today's call count                                   [数字]
      --month    Set this month's call count                              [数字]"# },
    Help { locale: "zh_CN", page: "create", text: r#"qqdocs create <title>

Create a new document

位置：
  title                                                          [字符串] [必需]

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --type
  [字符串] [可选值: "smartcanvas", "doc", "sheet", "slide", "mind", "flowchart",
                                   "smartsheet", "form"] [默认值: "smartcanvas"]
      --format   smartcanvas content format [字符串] [可选值: "mdx", "markdown"]
      --perm     private|link-read|link-edit                            [字符串]
      --content  Initial content (MDX or Markdown for smartcanvas)      [字符串]"# },
    Help { locale: "zh_CN", page: "upgrade", text: r#"qqdocs upgrade

Update qqdocs with the package manager that installed it

选项：
      --version  显示版本号                                               [布尔]
  -h, --help     显示帮助信息                                             [布尔]
      --check    Only say whether a newer version is out                  [布尔]
      --to       Version or dist-tag to install (default: latest)       [字符串]"# },
    Help { locale: "zh_TW", page: "", text: r#"qqdocs <command> [options]

命令：
  qqdocs tools [pattern]       List live Tencent Docs MCP tools
  qqdocs raw <tool>            Call a raw Tencent Docs MCP tool
  qqdocs ls [folder]           List recently viewed documents, or folder
                               contents when a folder ID is given  [別名： list]
  qqdocs search <query>        Search documents by keyword
  qqdocs read <ref>            Read document content
  qqdocs rename <ref> <title>  Rename a document                     [別名： mv]
  qqdocs open <ref>            Open a document in the default browser
  qqdocs cp <ref>              Copy a document                     [別名： copy]
  qqdocs delete <ref>          Dry-run document delete; prints required
                               --confirm=<4-digit-code>, then deletes when
                               provided                              [別名： rm]
  qqdocs info <ref>            Show document metadata
  qqdocs import <path>         Import a local file or create a doc from Markdown
                                                                 [別名： upload]
  qqdocs perm                  Permission subcommands: get <ref>; set <ref>
                               <private|link-read|link-edit>
  qqdocs space                 Space management commands
  qqdocs canvas                Smartcanvas commands
  qqdocs flowchart <title>     Create a flowchart/UML/infra diagram from Mermaid
                               syntax
  qqdocs sync                  Cache recent + root folder docs to
                               ~/.qqdocs/cache.json
  qqdocs usage                 Show API call usage and quota progress
  qqdocs create <title>        Create a new document
  qqdocs upgrade               Update qqdocs with the package manager that
                               installed it
  qqdocs completion            Generate shell completion script (source it in
                               your shell rc)

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]

<ref> accepts any of:
  - name   e.g. 'qqdocs-example'  (unique match required — use ID/URL if
  ambiguous)
  - ID     e.g. 'dFzLAbBjFuBr'
  - URL    e.g. 'https://docs.qq.com/aio/DZEZ6TEFiQmpGdUJy'

Note: name segments must be unique — duplicates throw; use ID/URL to
disambiguate."# },
    Help { locale: "zh_TW", page: "tools", text: r#"qqdocs tools [pattern]

List live Tencent Docs MCP tools

位置：
  pattern                                                                 [字串]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "raw", text: r#"qqdocs raw <tool>

Call a raw Tencent Docs MCP tool

位置：
  tool                                                             [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --json     JSON object arguments                    [字串] [預設值： "{}"]"# },
    Help { locale: "zh_TW", page: "ls", text: r#"qqdocs ls [folder]

List recently viewed documents, or folder contents when a folder ID is given

位置：
  folder  Folder ID (omit for recent docs, pass 'root' for root folder)   [字串]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
  -n, --count                                               [數字] [預設值： 20]
  -p, --page                                                 [數字] [預設值： 1]
      --json                                             [布林] [預設值： false]
  -d, --dates    Fetch and show last-modified dates (extra API calls)
                                                         [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "search", text: r#"qqdocs search <query>

Search documents by keyword

位置：
  query                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --json                                             [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "read", text: r#"qqdocs read <ref>

Read document content

位置：
  ref                                                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "rename", text: r#"qqdocs rename <ref> <title>

Rename a document

位置：
  ref                                                              [字串] [必填]
  title                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "open", text: r#"qqdocs open <ref>

Open a document in the default browser

位置：
  ref                                                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "cp", text: r#"qqdocs cp <ref>

Copy a document

位置：
  ref                                                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --title    New title for the copy                                   [字串]"# },
    Help { locale: "zh_TW", page: "delete", text: r#"qqdocs delete <ref>

Dry-run document delete; prints required --confirm=<4-digit-code>, then deletes
when provided

位置：
  ref                                                              [字串] [必填]

選項：
      --version         顯示版本                                          [布林]
  -h, --help            顯示說明                                          [布林]
  -c, --confirm, --sha  4-digit code derived from current document content[字串]"# },
    Help { locale: "zh_TW", page: "info", text: r#"qqdocs info <ref>

Show document metadata

位置：
  ref                                                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --json                                             [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "import", text: r#"qqdocs import <path>

Import a local file or create a doc from Markdown

位置：
  path  Local file path                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --title    Document title override                                  [字串]
      --perm     private|link-read|link-edit                              [字串]
      --space    Target space ID                                          [字串]
      --parent   Target parent node ID inside the space                   [字串]
      --poll     Import polling interval in ms            [數字] [預設值： 5000]
      --timeout  Import timeout in ms                   [數字] [預設值： 300000]"# },
    Help { locale: "zh_TW", page: "perm", text: r#"qqdocs perm

Permission subcommands: get <ref>; set <ref> <private|link-read|link-edit>

命令：
  qqdocs perm get <ref>           Get document permission
  qqdocs perm set <ref> <policy>  Set document permission

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "perm get", text: r#"qqdocs perm get <ref>

Get document permission

位置：
  ref                                                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "perm set", text: r#"qqdocs perm set <ref> <policy>

Set document permission

位置：
  ref                                                              [字串] [必填]
  policy  private|link-read|link-edit                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "space", text: r#"qqdocs space

Space management commands

命令：
  qqdocs space list                        List spaces
  qqdocs space create <title>              Create a new space
  qqdocs space ls <space>                  List nodes inside a space
  qqdocs space mkdir <space> <title>       Create a folder inside a space
  qqdocs space mkdoc <space> <title>       Create a document node inside a space
  qqdocs space link <space> <title> <url>  Create a link node inside a space
  qqdocs space rm <space> <node>           Delete a node from a space
  qqdocs space move <ref> <space>          Move a document into a space

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "space list", text: r#"qqdocs space list

List spaces

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
  -p, --page                                                 [數字] [預設值： 0]
      --scope                          [字串] [可選值： "all", "mine", "joined"]
      --order                   [字串] [可選值： "preview", "edited", "created"]
      --asc                                              [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "space create", text: r#"qqdocs space create <title>

Create a new space

位置：
  title                                                            [字串] [必填]

選項：
      --version      顯示版本                                             [布林]
  -h, --help         顯示說明                                             [布林]
      --description                                                       [字串]"# },
    Help { locale: "zh_TW", page: "space ls", text: r#"qqdocs space ls <space>

List nodes inside a space

位置：
  space                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --parent   Parent node ID                                           [字串]
  -p, --page                                                 [數字] [預設值： 0]"# },
    Help { locale: "zh_TW", page: "space mkdir", text: r#"qqdocs space mkdir <space> <title>

Create a folder inside a space

位置：
  space                                                            [字串] [必填]
  title                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --parent   Parent node ID                                           [字串]
      --before                                           [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "space mkdoc", text: r#"qqdocs space mkdoc <space> <title>

Create a document node inside a space

位置：
  space                                                            [字串] [必填]
  title                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --type
   [字串] [可選值： "smartcanvas", "doc", "sheet", "slide", "mind", "flowchart",
                                  "smartsheet", "form"] [預設值： "smartcanvas"]
      --parent   Parent node ID                                           [字串]
      --before                                           [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "space link", text: r#"qqdocs space link <space> <title> <url>

Create a link node inside a space

位置：
  space                                                            [字串] [必填]
  title                                                            [字串] [必填]
  url                                                              [字串] [必填]

選項：
      --version      顯示版本                                             [布林]
  -h, --help         顯示說明                                             [布林]
      --description                                                       [字串]
      --parent       Parent node ID                                       [字串]
      --before                                           [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "space rm", text: r#"qqdocs space rm <space> <node>

Delete a node from a space

位置：
  space                                                            [字串] [必填]
  node                                                             [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --all      Delete the whole subtree                [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "space move", text: r#"qqdocs space move <ref> <space>

Move a document into a space

位置：
  ref                                                              [字串] [必填]
  space                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --parent   Target parent node ID                                    [字串]"# },
    Help { locale: "zh_TW", page: "canvas", text: r#"qqdocs canvas

Smartcanvas commands

命令：
  qqdocs canvas read <ref>           Read smartcanvas content as MDX
  qqdocs canvas find <ref> <query>   Find blocks in a smartcanvas document
  qqdocs canvas edit <ref> <action>  Edit a smartcanvas document

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "canvas read", text: r#"qqdocs canvas read <ref>

Read smartcanvas content as MDX

位置：
  ref                                                              [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --page     Page ID                                                  [字串]
      --size                                                              [數字]
      --next     Pagination token                                         [字串]
      --all      Follow next_token until the whole document is read
                                                         [布林] [預設值： false]"# },
    Help { locale: "zh_TW", page: "canvas find", text: r#"qqdocs canvas find <ref> <query>

Find blocks in a smartcanvas document

位置：
  ref                                                              [字串] [必填]
  query                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]"# },
    Help { locale: "zh_TW", page: "canvas edit", text: r#"qqdocs canvas edit <ref> <action>

Edit a smartcanvas document

位置：
  ref                                                              [字串] [必填]
  action                                                           [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --id       Target block ID                                          [字串]
      --content  MDX content                                              [字串]"# },
    Help { locale: "zh_TW", page: "flowchart", text: r#"qqdocs flowchart <title>

Create a flowchart/UML/infra diagram from Mermaid syntax

位置：
  title                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
  -m, --mermaid  Mermaid syntax string                                    [字串]
  -f, --file     Path to .mmd/.mermaid file                               [字串]
      --perm     private|link-read|link-edit                              [字串]"# },
    Help { locale: "zh_TW", page: "usage", text: r#"qqdocs usage

Show API call usage and quota progress

命令：
  qqdocs usage calibrate  Manually set today's/month's call count and/or tier

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --tier     Override membership tier
                                      [字串] [可選值： "free", "member", "plus"]"# },
    Help { locale: "zh_TW", page: "usage calibrate", text: r#"qqdocs usage calibrate

Manually set today's/month's call count and/or tier

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --tier     Set inferred tier    [字串] [可選值： "free", "member", "plus"]
      --today    Set today's call count                                   [數字]
      --month    Set this month's call count                              [數字]"# },
    Help { locale: "zh_TW", page: "create", text: r#"qqdocs create <title>

Create a new document

位置：
  title                                                            [字串] [必填]

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --type
   [字串] [可選值： "smartcanvas", "doc", "sheet", "slide", "mind", "flowchart",
                                  "smartsheet", "form"] [預設值： "smartcanvas"]
      --format   smartcanvas content format  [字串] [可選值： "mdx", "markdown"]
      --perm     private|link-read|link-edit                              [字串]
      --content  Initial content (MDX or Markdown for smartcanvas)        [字串]"# },
    Help { locale: "zh_TW", page: "upgrade", text: r#"qqdocs upgrade

Update qqdocs with the package manager that installed it

選項：
      --version  顯示版本                                                 [布林]
  -h, --help     顯示說明                                                 [布林]
      --check    Only say whether a newer version is out                  [布林]
      --to       Version or dist-tag to install (default: latest)         [字串]"# },
    Help { locale: "ja", page: "", text: r#"qqdocs <command> [options]

コマンド:
  qqdocs tools [pattern]       List live Tencent Docs MCP tools
  qqdocs raw <tool>            Call a raw Tencent Docs MCP tool
  qqdocs ls [folder]           List recently viewed documents, or folder
                               contents when a folder ID is given
                                                              [エイリアス: list]
  qqdocs search <query>        Search documents by keyword
  qqdocs read <ref>            Read document content
  qqdocs rename <ref> <title>  Rename a document                [エイリアス: mv]
  qqdocs open <ref>            Open a document in the default browser
  qqdocs cp <ref>              Copy a document                [エイリアス: copy]
  qqdocs delete <ref>          Dry-run document delete; prints required
                               --confirm=<4-digit-code>, then deletes when
                               provided                         [エイリアス: rm]
  qqdocs info <ref>            Show document metadata
  qqdocs import <path>         Import a local file or create a doc from Markdown
                                                            [エイリアス: upload]
  qqdocs perm                  Permission subcommands: get <ref>; set <ref>
                               <private|link-read|link-edit>
  qqdocs space                 Space management commands
  qqdocs canvas                Smartcanvas commands
  qqdocs flowchart <title>     Create a flowchart/UML/infra diagram from Mermaid
                               syntax
  qqdocs sync                  Cache recent + root folder docs to
                               ~/.qqdocs/cache.json
  qqdocs usage                 Show API call usage and quota progress
  qqdocs create <title>        Create a new document
  qqdocs upgrade               Update qqdocs with the package manager that
                               installed it
  qqdocs completion            Generate shell completion script (source it in
                               your shell rc)

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]

<ref> accepts any of:
  - name   e.g. 'qqdocs-example'  (unique match required — use ID/URL if
  ambiguous)
  - ID     e.g. 'dFzLAbBjFuBr'
  - URL    e.g. 'https://docs.qq.com/aio/DZEZ6TEFiQmpGdUJy'

Note: name segments must be unique — duplicates throw; use ID/URL to
disambiguate."# },
    Help { locale: "ja", page: "tools", text: r#"qqdocs tools [pattern]

List live Tencent Docs MCP tools

位置:
  pattern                                                               [文字列]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "raw", text: r#"qqdocs raw <tool>

Call a raw Tencent Docs MCP tool

位置:
  tool                                                           [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --json     JSON object arguments               [文字列] [デフォルト: "{}"]"# },
    Help { locale: "ja", page: "ls", text: r#"qqdocs ls [folder]

List recently viewed documents, or folder contents when a folder ID is given

位置:
  folder  Folder ID (omit for recent docs, pass 'root' for root folder) [文字列]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
  -n, --count                                            [数値] [デフォルト: 20]
  -p, --page                                              [数値] [デフォルト: 1]
      --json                                          [真偽] [デフォルト: false]
  -d, --dates    Fetch and show last-modified dates (extra API calls)
                                                      [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "search", text: r#"qqdocs search <query>

Search documents by keyword

位置:
  query                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --json                                          [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "read", text: r#"qqdocs read <ref>

Read document content

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "rename", text: r#"qqdocs rename <ref> <title>

Rename a document

位置:
  ref                                                            [文字列] [必須]
  title                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "open", text: r#"qqdocs open <ref>

Open a document in the default browser

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "cp", text: r#"qqdocs cp <ref>

Copy a document

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --title    New title for the copy                                 [文字列]"# },
    Help { locale: "ja", page: "delete", text: r#"qqdocs delete <ref>

Dry-run document delete; prints required --confirm=<4-digit-code>, then deletes
when provided

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version         バージョンを表示                                  [真偽]
  -h, --help            ヘルプを表示                                      [真偽]
  -c, --confirm, --sha  4-digit code derived from current document content
                                                                        [文字列]"# },
    Help { locale: "ja", page: "info", text: r#"qqdocs info <ref>

Show document metadata

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --json                                          [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "import", text: r#"qqdocs import <path>

Import a local file or create a doc from Markdown

位置:
  path  Local file path                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --title    Document title override                                [文字列]
      --perm     private|link-read|link-edit                            [文字列]
      --space    Target space ID                                        [文字列]
      --parent   Target parent node ID inside the space                 [文字列]
      --poll     Import polling interval in ms         [数値] [デフォルト: 5000]
      --timeout  Import timeout in ms                [数値] [デフォルト: 300000]"# },
    Help { locale: "ja", page: "perm", text: r#"qqdocs perm

Permission subcommands: get <ref>; set <ref> <private|link-read|link-edit>

コマンド:
  qqdocs perm get <ref>           Get document permission
  qqdocs perm set <ref> <policy>  Set document permission

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "perm get", text: r#"qqdocs perm get <ref>

Get document permission

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "perm set", text: r#"qqdocs perm set <ref> <policy>

Set document permission

位置:
  ref                                                            [文字列] [必須]
  policy  private|link-read|link-edit                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "space", text: r#"qqdocs space

Space management commands

コマンド:
  qqdocs space list                        List spaces
  qqdocs space create <title>              Create a new space
  qqdocs space ls <space>                  List nodes inside a space
  qqdocs space mkdir <space> <title>       Create a folder inside a space
  qqdocs space mkdoc <space> <title>       Create a document node inside a space
  qqdocs space link <space> <title> <url>  Create a link node inside a space
  qqdocs space rm <space> <node>           Delete a node from a space
  qqdocs space move <ref> <space>          Move a document into a space

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "space list", text: r#"qqdocs space list

List spaces

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
  -p, --page                                              [数値] [デフォルト: 0]
      --scope               [文字列] [選択してください: "all", "mine", "joined"]
      --order        [文字列] [選択してください: "preview", "edited", "created"]
      --asc                                           [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "space create", text: r#"qqdocs space create <title>

Create a new space

位置:
  title                                                          [文字列] [必須]

オプション:
      --version      バージョンを表示                                     [真偽]
  -h, --help         ヘルプを表示                                         [真偽]
      --description                                                     [文字列]"# },
    Help { locale: "ja", page: "space ls", text: r#"qqdocs space ls <space>

List nodes inside a space

位置:
  space                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --parent   Parent node ID                                         [文字列]
  -p, --page                                              [数値] [デフォルト: 0]"# },
    Help { locale: "ja", page: "space mkdir", text: r#"qqdocs space mkdir <space> <title>

Create a folder inside a space

位置:
  space                                                          [文字列] [必須]
  title                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --parent   Parent node ID                                         [文字列]
      --before                                        [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "space mkdoc", text: r#"qqdocs space mkdoc <space> <title>

Create a document node inside a space

位置:
  space                                                          [文字列] [必須]
  title                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --type
     [文字列] [選択してください: "smartcanvas", "doc", "sheet", "slide", "mind",
                  "flowchart", "smartsheet", "form"] [デフォルト: "smartcanvas"]
      --parent   Parent node ID                                         [文字列]
      --before                                        [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "space link", text: r#"qqdocs space link <space> <title> <url>

Create a link node inside a space

位置:
  space                                                          [文字列] [必須]
  title                                                          [文字列] [必須]
  url                                                            [文字列] [必須]

オプション:
      --version      バージョンを表示                                     [真偽]
  -h, --help         ヘルプを表示                                         [真偽]
      --description                                                     [文字列]
      --parent       Parent node ID                                     [文字列]
      --before                                        [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "space rm", text: r#"qqdocs space rm <space> <node>

Delete a node from a space

位置:
  space                                                          [文字列] [必須]
  node                                                           [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --all      Delete the whole subtree             [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "space move", text: r#"qqdocs space move <ref> <space>

Move a document into a space

位置:
  ref                                                            [文字列] [必須]
  space                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --parent   Target parent node ID                                  [文字列]"# },
    Help { locale: "ja", page: "canvas", text: r#"qqdocs canvas

Smartcanvas commands

コマンド:
  qqdocs canvas read <ref>           Read smartcanvas content as MDX
  qqdocs canvas find <ref> <query>   Find blocks in a smartcanvas document
  qqdocs canvas edit <ref> <action>  Edit a smartcanvas document

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "canvas read", text: r#"qqdocs canvas read <ref>

Read smartcanvas content as MDX

位置:
  ref                                                            [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --page     Page ID                                                [文字列]
      --size                                                              [数値]
      --next     Pagination token                                       [文字列]
      --all      Follow next_token until the whole document is read
                                                      [真偽] [デフォルト: false]"# },
    Help { locale: "ja", page: "canvas find", text: r#"qqdocs canvas find <ref> <query>

Find blocks in a smartcanvas document

位置:
  ref                                                            [文字列] [必須]
  query                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]"# },
    Help { locale: "ja", page: "canvas edit", text: r#"qqdocs canvas edit <ref> <action>

Edit a smartcanvas document

位置:
  ref                                                            [文字列] [必須]
  action                                                         [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --id       Target block ID                                        [文字列]
      --content  MDX content                                            [文字列]"# },
    Help { locale: "ja", page: "flowchart", text: r#"qqdocs flowchart <title>

Create a flowchart/UML/infra diagram from Mermaid syntax

位置:
  title                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
  -m, --mermaid  Mermaid syntax string                                  [文字列]
  -f, --file     Path to .mmd/.mermaid file                             [文字列]
      --perm     private|link-read|link-edit                            [文字列]"# },
    Help { locale: "ja", page: "usage", text: r#"qqdocs usage

Show API call usage and quota progress

コマンド:
  qqdocs usage calibrate  Manually set today's/month's call count and/or tier

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --tier     Override membership tier
                           [文字列] [選択してください: "free", "member", "plus"]"# },
    Help { locale: "ja", page: "usage calibrate", text: r#"qqdocs usage calibrate

Manually set today's/month's call count and/or tier

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --tier     Set inferred tier
                           [文字列] [選択してください: "free", "member", "plus"]
      --today    Set today's call count                                   [数値]
      --month    Set this month's call count                              [数値]"# },
    Help { locale: "ja", page: "create", text: r#"qqdocs create <title>

Create a new document

位置:
  title                                                          [文字列] [必須]

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --type
     [文字列] [選択してください: "smartcanvas", "doc", "sheet", "slide", "mind",
                  "flowchart", "smartsheet", "form"] [デフォルト: "smartcanvas"]
      --format   smartcanvas content format
                                  [文字列] [選択してください: "mdx", "markdown"]
      --perm     private|link-read|link-edit                            [文字列]
      --content  Initial content (MDX or Markdown for smartcanvas)      [文字列]"# },
    Help { locale: "ja", page: "upgrade", text: r#"qqdocs upgrade

Update qqdocs with the package manager that installed it

オプション:
      --version  バージョンを表示                                         [真偽]
  -h, --help     ヘルプを表示                                             [真偽]
      --check    Only say whether a newer version is out                  [真偽]
      --to       Version or dist-tag to install (default: latest)       [文字列]"# },
    Help { locale: "ko", page: "", text: r#"qqdocs <command> [options]

명령:
  qqdocs tools [pattern]       List live Tencent Docs MCP tools
  qqdocs raw <tool>            Call a raw Tencent Docs MCP tool
  qqdocs ls [folder]           List recently viewed documents, or folder
                               contents when a folder ID is given   [별칭: list]
  qqdocs search <query>        Search documents by keyword
  qqdocs read <ref>            Read document content
  qqdocs rename <ref> <title>  Rename a document                      [별칭: mv]
  qqdocs open <ref>            Open a document in the default browser
  qqdocs cp <ref>              Copy a document                      [별칭: copy]
  qqdocs delete <ref>          Dry-run document delete; prints required
                               --confirm=<4-digit-code>, then deletes when
                               provided                               [별칭: rm]
  qqdocs info <ref>            Show document metadata
  qqdocs import <path>         Import a local file or create a doc from Markdown
                                                                  [별칭: upload]
  qqdocs perm                  Permission subcommands: get <ref>; set <ref>
                               <private|link-read|link-edit>
  qqdocs space                 Space management commands
  qqdocs canvas                Smartcanvas commands
  qqdocs flowchart <title>     Create a flowchart/UML/infra diagram from Mermaid
                               syntax
  qqdocs sync                  Cache recent + root folder docs to
                               ~/.qqdocs/cache.json
  qqdocs usage                 Show API call usage and quota progress
  qqdocs create <title>        Create a new document
  qqdocs upgrade               Update qqdocs with the package manager that
                               installed it
  qqdocs completion            Generate shell completion script (source it in
                               your shell rc)

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]

<ref> accepts any of:
  - name   e.g. 'qqdocs-example'  (unique match required — use ID/URL if
  ambiguous)
  - ID     e.g. 'dFzLAbBjFuBr'
  - URL    e.g. 'https://docs.qq.com/aio/DZEZ6TEFiQmpGdUJy'

Note: name segments must be unique — duplicates throw; use ID/URL to
disambiguate."# },
    Help { locale: "ko", page: "tools", text: r#"qqdocs tools [pattern]

List live Tencent Docs MCP tools

위치:
  pattern                                                               [문자열]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "raw", text: r#"qqdocs raw <tool>

Call a raw Tencent Docs MCP tool

위치:
  tool                                                           [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --json     JSON object arguments                   [문자열] [기본값: "{}"]"# },
    Help { locale: "ko", page: "ls", text: r#"qqdocs ls [folder]

List recently viewed documents, or folder contents when a folder ID is given

위치:
  folder  Folder ID (omit for recent docs, pass 'root' for root folder) [문자열]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
  -n, --count                                                [숫자] [기본값: 20]
  -p, --page                                                  [숫자] [기본값: 1]
      --json                                            [불리언] [기본값: false]
  -d, --dates    Fetch and show last-modified dates (extra API calls)
                                                        [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "search", text: r#"qqdocs search <query>

Search documents by keyword

위치:
  query                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --json                                            [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "read", text: r#"qqdocs read <ref>

Read document content

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "rename", text: r#"qqdocs rename <ref> <title>

Rename a document

위치:
  ref                                                            [문자열] [필수]
  title                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "open", text: r#"qqdocs open <ref>

Open a document in the default browser

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "cp", text: r#"qqdocs cp <ref>

Copy a document

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --title    New title for the copy                                 [문자열]"# },
    Help { locale: "ko", page: "delete", text: r#"qqdocs delete <ref>

Dry-run document delete; prints required --confirm=<4-digit-code>, then deletes
when provided

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version         버전 표시                                       [불리언]
  -h, --help            도움말 표시                                     [불리언]
  -c, --confirm, --sha  4-digit code derived from current document content
                                                                        [문자열]"# },
    Help { locale: "ko", page: "info", text: r#"qqdocs info <ref>

Show document metadata

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --json                                            [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "import", text: r#"qqdocs import <path>

Import a local file or create a doc from Markdown

위치:
  path  Local file path                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --title    Document title override                                [문자열]
      --perm     private|link-read|link-edit                            [문자열]
      --space    Target space ID                                        [문자열]
      --parent   Target parent node ID inside the space                 [문자열]
      --poll     Import polling interval in ms             [숫자] [기본값: 5000]
      --timeout  Import timeout in ms                    [숫자] [기본값: 300000]"# },
    Help { locale: "ko", page: "perm", text: r#"qqdocs perm

Permission subcommands: get <ref>; set <ref> <private|link-read|link-edit>

명령:
  qqdocs perm get <ref>           Get document permission
  qqdocs perm set <ref> <policy>  Set document permission

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "perm get", text: r#"qqdocs perm get <ref>

Get document permission

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "perm set", text: r#"qqdocs perm set <ref> <policy>

Set document permission

위치:
  ref                                                            [문자열] [필수]
  policy  private|link-read|link-edit                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "space", text: r#"qqdocs space

Space management commands

명령:
  qqdocs space list                        List spaces
  qqdocs space create <title>              Create a new space
  qqdocs space ls <space>                  List nodes inside a space
  qqdocs space mkdir <space> <title>       Create a folder inside a space
  qqdocs space mkdoc <space> <title>       Create a document node inside a space
  qqdocs space link <space> <title> <url>  Create a link node inside a space
  qqdocs space rm <space> <node>           Delete a node from a space
  qqdocs space move <ref> <space>          Move a document into a space

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "space list", text: r#"qqdocs space list

List spaces

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
  -p, --page                                                  [숫자] [기본값: 0]
      --scope                         [문자열] [선택지: "all", "mine", "joined"]
      --order                  [문자열] [선택지: "preview", "edited", "created"]
      --asc                                             [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "space create", text: r#"qqdocs space create <title>

Create a new space

위치:
  title                                                          [문자열] [필수]

옵션:
      --version      버전 표시                                          [불리언]
  -h, --help         도움말 표시                                        [불리언]
      --description                                                     [문자열]"# },
    Help { locale: "ko", page: "space ls", text: r#"qqdocs space ls <space>

List nodes inside a space

위치:
  space                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --parent   Parent node ID                                         [문자열]
  -p, --page                                                  [숫자] [기본값: 0]"# },
    Help { locale: "ko", page: "space mkdir", text: r#"qqdocs space mkdir <space> <title>

Create a folder inside a space

위치:
  space                                                          [문자열] [필수]
  title                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --parent   Parent node ID                                         [문자열]
      --before                                          [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "space mkdoc", text: r#"qqdocs space mkdoc <space> <title>

Create a document node inside a space

위치:
  space                                                          [문자열] [필수]
  title                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --type
  [문자열] [선택지: "smartcanvas", "doc", "sheet", "slide", "mind", "flowchart",
                                   "smartsheet", "form"] [기본값: "smartcanvas"]
      --parent   Parent node ID                                         [문자열]
      --before                                          [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "space link", text: r#"qqdocs space link <space> <title> <url>

Create a link node inside a space

위치:
  space                                                          [문자열] [필수]
  title                                                          [문자열] [필수]
  url                                                            [문자열] [필수]

옵션:
      --version      버전 표시                                          [불리언]
  -h, --help         도움말 표시                                        [불리언]
      --description                                                     [문자열]
      --parent       Parent node ID                                     [문자열]
      --before                                          [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "space rm", text: r#"qqdocs space rm <space> <node>

Delete a node from a space

위치:
  space                                                          [문자열] [필수]
  node                                                           [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --all      Delete the whole subtree               [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "space move", text: r#"qqdocs space move <ref> <space>

Move a document into a space

위치:
  ref                                                            [문자열] [필수]
  space                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --parent   Target parent node ID                                  [문자열]"# },
    Help { locale: "ko", page: "canvas", text: r#"qqdocs canvas

Smartcanvas commands

명령:
  qqdocs canvas read <ref>           Read smartcanvas content as MDX
  qqdocs canvas find <ref> <query>   Find blocks in a smartcanvas document
  qqdocs canvas edit <ref> <action>  Edit a smartcanvas document

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "canvas read", text: r#"qqdocs canvas read <ref>

Read smartcanvas content as MDX

위치:
  ref                                                            [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --page     Page ID                                                [문자열]
      --size                                                              [숫자]
      --next     Pagination token                                       [문자열]
      --all      Follow next_token until the whole document is read
                                                        [불리언] [기본값: false]"# },
    Help { locale: "ko", page: "canvas find", text: r#"qqdocs canvas find <ref> <query>

Find blocks in a smartcanvas document

위치:
  ref                                                            [문자열] [필수]
  query                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]"# },
    Help { locale: "ko", page: "canvas edit", text: r#"qqdocs canvas edit <ref> <action>

Edit a smartcanvas document

위치:
  ref                                                            [문자열] [필수]
  action                                                         [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --id       Target block ID                                        [문자열]
      --content  MDX content                                            [문자열]"# },
    Help { locale: "ko", page: "flowchart", text: r#"qqdocs flowchart <title>

Create a flowchart/UML/infra diagram from Mermaid syntax

위치:
  title                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
  -m, --mermaid  Mermaid syntax string                                  [문자열]
  -f, --file     Path to .mmd/.mermaid file                             [문자열]
      --perm     private|link-read|link-edit                            [문자열]"# },
    Help { locale: "ko", page: "usage", text: r#"qqdocs usage

Show API call usage and quota progress

명령:
  qqdocs usage calibrate  Manually set today's/month's call count and/or tier

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --tier     Override membership tier
                                     [문자열] [선택지: "free", "member", "plus"]"# },
    Help { locale: "ko", page: "usage calibrate", text: r#"qqdocs usage calibrate

Manually set today's/month's call count and/or tier

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --tier     Set inferred tier   [문자열] [선택지: "free", "member", "plus"]
      --today    Set today's call count                                   [숫자]
      --month    Set this month's call count                              [숫자]"# },
    Help { locale: "ko", page: "create", text: r#"qqdocs create <title>

Create a new document

위치:
  title                                                          [문자열] [필수]

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --type
  [문자열] [선택지: "smartcanvas", "doc", "sheet", "slide", "mind", "flowchart",
                                   "smartsheet", "form"] [기본값: "smartcanvas"]
      --format   smartcanvas content format [문자열] [선택지: "mdx", "markdown"]
      --perm     private|link-read|link-edit                            [문자열]
      --content  Initial content (MDX or Markdown for smartcanvas)      [문자열]"# },
    Help { locale: "ko", page: "upgrade", text: r#"qqdocs upgrade

Update qqdocs with the package manager that installed it

옵션:
      --version  버전 표시                                              [불리언]
  -h, --help     도움말 표시                                            [불리언]
      --check    Only say whether a newer version is out                [불리언]
      --to       Version or dist-tag to install (default: latest)       [문자열]"# },
];
