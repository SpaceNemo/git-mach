import type { DiffHunk } from '@/types/git'

export interface HighlightToken {
  text: string
  kind: 'plain' | 'keyword' | 'string' | 'number' | 'comment' | 'type' | 'word-add' | 'word-del'
}

export interface RenderedUnifiedRow {
  key: string
  kind: 'hunk-header' | 'line'
  hunkIndex: number
  headerText?: string
  rawPatch?: string
  origin?: string
  oldLineno?: number | null
  newLineno?: number | null
  tokens?: HighlightToken[]
}

export interface RenderedSplitRow {
  key: string
  kind: 'hunk-header' | 'pair'
  hunkIndex: number
  headerText?: string
  rawPatch?: string
  leftOrigin?: string
  leftLineno?: number | null
  leftTokens?: HighlightToken[]
  rightOrigin?: string
  rightLineno?: number | null
  rightTokens?: HighlightToken[]
}

export interface DiffWorkerRequest {
  id: number
  filePath: string
  hunks: DiffHunk[]
  mode: 'unified' | 'split'
}

export interface DiffWorkerResponse {
  id: number
  unifiedRows: RenderedUnifiedRow[]
  splitRows: RenderedSplitRow[]
}

const KEYWORDS = new Set([
  'import', 'export', 'from', 'const', 'let', 'var', 'function', 'return', 'if', 'else', 'for',
  'while', 'switch', 'case', 'break', 'continue', 'async', 'await', 'type', 'interface', 'class',
  'extends', 'implements', 'new', 'try', 'catch', 'finally', 'throw', 'fn', 'pub', 'use', 'mod',
  'struct', 'enum', 'impl', 'match', 'trait', 'where', 'crate', 'self', 'super', 'def', 'elif',
  'pass', 'with', 'as', 'in', 'not', 'and', 'or', 'true', 'false', 'null', 'undefined', 'None',
  'Some', 'Ok', 'Err', 'mut', 'ref', 'static',
])

const TOKEN_RE = /(\/\/.*$|#.*$|`[^`]*`|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\b\d+(?:\.\d+)?\b|\b[A-Z][A-Za-z0-9_]*\b|\b[a-z_][a-zA-Z0-9_]*\b)/gm

function tokenizeSyntax(text: string): HighlightToken[] {
  if (!text) return [{ text: '', kind: 'plain' }]
  const tokens: HighlightToken[] = []
  let lastIndex = 0
  TOKEN_RE.lastIndex = 0
  let m: RegExpExecArray | null

  while ((m = TOKEN_RE.exec(text)) !== null) {
    if (m.index > lastIndex) {
      tokens.push({ text: text.slice(lastIndex, m.index), kind: 'plain' })
    }
    const word = m[0]
    let kind: HighlightToken['kind'] = 'plain'
    if (word.startsWith('//') || word.startsWith('#')) {
      kind = 'comment'
    } else if (word.startsWith('"') || word.startsWith("'") || word.startsWith('`')) {
      kind = 'string'
    } else if (/^\d/.test(word)) {
      kind = 'number'
    } else if (KEYWORDS.has(word)) {
      kind = 'keyword'
    } else if (/^[A-Z]/.test(word)) {
      kind = 'type'
    }
    tokens.push({ text: word, kind })
    lastIndex = TOKEN_RE.lastIndex
  }
  if (lastIndex < text.length) {
    tokens.push({ text: text.slice(lastIndex), kind: 'plain' })
  }
  return tokens
}

function computeInlineDiff(
  oldLine: string,
  newLine: string,
): { oldTokens: HighlightToken[]; newTokens: HighlightToken[] } {
  if (oldLine === newLine || oldLine.length > 400 || newLine.length > 400) {
    return {
      oldTokens: tokenizeSyntax(oldLine),
      newTokens: tokenizeSyntax(newLine),
    }
  }
  let prefix = 0
  const minLen = Math.min(oldLine.length, newLine.length)
  while (prefix < minLen && oldLine[prefix] === newLine[prefix]) {
    prefix++
  }
  let suffix = 0
  while (
    suffix < minLen - prefix &&
    oldLine[oldLine.length - 1 - suffix] === newLine[newLine.length - 1 - suffix]
  ) {
    suffix++
  }

  const build = (str: string, diffKind: 'word-del' | 'word-add'): HighlightToken[] => {
    const out: HighlightToken[] = []
    const pre = str.slice(0, prefix)
    const mid = str.slice(prefix, str.length - suffix)
    const suf = suffix > 0 ? str.slice(str.length - suffix) : ''
    if (pre) out.push(...tokenizeSyntax(pre))
    if (mid) out.push({ text: mid, kind: diffKind })
    if (suf) out.push(...tokenizeSyntax(suf))
    return out.length ? out : [{ text: '', kind: 'plain' }]
  }

  return {
    oldTokens: build(oldLine, 'word-del'),
    newTokens: build(newLine, 'word-add'),
  }
}

self.onmessage = (event: MessageEvent<DiffWorkerRequest>) => {
  const { id, hunks } = event.data
  const unifiedRows: RenderedUnifiedRow[] = []
  const splitRows: RenderedSplitRow[] = []

  for (const hunk of hunks) {
    unifiedRows.push({
      key: `uh-${hunk.index}`,
      kind: 'hunk-header',
      hunkIndex: hunk.index,
      headerText: hunk.header,
      rawPatch: hunk.rawPatch,
    })

    splitRows.push({
      key: `sh-${hunk.index}`,
      kind: 'hunk-header',
      hunkIndex: hunk.index,
      headerText: hunk.header,
      rawPatch: hunk.rawPatch,
    })

    // 将连续 '-' 与 '+' 配对，实现行内词级高亮和 Split 对齐
    const lines = hunk.lines
    let i = 0
    while (i < lines.length) {
      const cur = lines[i]
      if (cur.origin === ' ') {
        const toks = tokenizeSyntax(cur.content)
        unifiedRows.push({
          key: `ul-${hunk.index}-${i}`,
          kind: 'line',
          hunkIndex: hunk.index,
          origin: ' ',
          oldLineno: cur.oldLineno,
          newLineno: cur.newLineno,
          tokens: toks,
        })
        splitRows.push({
          key: `sp-${hunk.index}-${i}`,
          kind: 'pair',
          hunkIndex: hunk.index,
          leftOrigin: ' ',
          leftLineno: cur.oldLineno,
          leftTokens: toks,
          rightOrigin: ' ',
          rightLineno: cur.newLineno,
          rightTokens: toks,
        })
        i++
        continue
      }

      const delBatch: typeof lines = []
      while (i < lines.length && lines[i].origin === '-') {
        delBatch.push(lines[i])
        i++
      }
      const addBatch: typeof lines = []
      while (i < lines.length && lines[i].origin === '+') {
        addBatch.push(lines[i])
        i++
      }

      const pairCount = Math.min(delBatch.length, addBatch.length)
      const delTokensList: HighlightToken[][] = []
      const addTokensList: HighlightToken[][] = []

      for (let k = 0; k < delBatch.length; k++) {
        if (k < pairCount) {
          const { oldTokens, newTokens } = computeInlineDiff(
            delBatch[k].content,
            addBatch[k].content,
          )
          delTokensList.push(oldTokens)
          addTokensList.push(newTokens)
        } else {
          delTokensList.push(tokenizeSyntax(delBatch[k].content))
        }
      }
      for (let k = pairCount; k < addBatch.length; k++) {
        addTokensList.push(tokenizeSyntax(addBatch[k].content))
      }

      for (let k = 0; k < delBatch.length; k++) {
        unifiedRows.push({
          key: `ul-d-${hunk.index}-${i}-${k}`,
          kind: 'line',
          hunkIndex: hunk.index,
          origin: '-',
          oldLineno: delBatch[k].oldLineno,
          newLineno: null,
          tokens: delTokensList[k],
        })
      }
      for (let k = 0; k < addBatch.length; k++) {
        unifiedRows.push({
          key: `ul-a-${hunk.index}-${i}-${k}`,
          kind: 'line',
          hunkIndex: hunk.index,
          origin: '+',
          oldLineno: null,
          newLineno: addBatch[k].newLineno,
          tokens: addTokensList[k],
        })
      }

      const maxBatch = Math.max(delBatch.length, addBatch.length)
      for (let k = 0; k < maxBatch; k++) {
        const d = delBatch[k]
        const a = addBatch[k]
        splitRows.push({
          key: `sp-b-${hunk.index}-${i}-${k}`,
          kind: 'pair',
          hunkIndex: hunk.index,
          leftOrigin: d ? '-' : 'empty',
          leftLineno: d?.oldLineno ?? null,
          leftTokens: d ? delTokensList[k] : undefined,
          rightOrigin: a ? '+' : 'empty',
          rightLineno: a?.newLineno ?? null,
          rightTokens: a ? addTokensList[k] : undefined,
        })
      }
    }
  }

  const resp: DiffWorkerResponse = { id, unifiedRows, splitRows }
  self.postMessage(resp)
}
