// Run against the installed IA checkout even in a session with stale discovery.
import { createRequire } from 'node:module'
import { realpathSync, readFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const workspace = fileURLToPath(new URL('../', import.meta.url))
const entry = realpathSync(process.env.IA_ENTRY || execFileSync('which', ['ia'], { encoding:'utf8' }).trim())
const require = createRequire(entry)
const { Client } = require('@modelcontextprotocol/client')
const { StdioClientTransport } = require('@modelcontextprotocol/client/stdio')
const client = new Client({ name:'m1-workspace', version:'1.0.0' })
const [action = 'list', name] = process.argv.slice(2)
async function call(name, args) {
  const r = await client.callTool({name, arguments:args})
  if (r.isError) throw Error(r.content[0].text)
  const result = r.structuredContent ?? JSON.parse(r.content[0].text)
  if (result.error) throw Error(result.error.message)
  return result
}
async function run() {
  await client.connect(new StdioClientTransport({command:process.execPath, args:[entry,'mcp'], cwd:workspace}))
  if (action === 'call' && name) return call(name, JSON.parse(readFileSync(0,'utf8')))
  if (action === 'guide' && name) return call('guided_workflows', {
    action:'render', workflow_id:name, arguments:{workspace}
  })
  if (action !== 'list') throw Error('Use list, guide NAME or call NAME with JSON on stdin')
  const tools = []
  let cursor
  do {
    const page = await client.listTools({cursor})
    tools.push(...page.tools.map(t => t.name))
    cursor = page.nextCursor
  } while (cursor)
  const { workflows } = await call('guided_workflows', {action:'list'})
  return {server:client.getServerVersion(), count:tools.length, tools,
    workflows:workflows.map(w => w.workflow_id ?? w.id)}
}
try {
  console.log(JSON.stringify(await run(), null, 2))
} catch (e) {
  console.error(e.message)
  process.exitCode = 1
} finally {
  await client.close()
}
