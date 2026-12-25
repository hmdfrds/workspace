// Written by the workspace, which replaces this file when it changes. It gives opencode three things in this folder:
// the tools of the workspace, the agent that leads the work, and the check before a push.
const settings = "SETTINGS"

// Rules of an agent come after those that Firda wrote, and the last one that fits wins. So this file only ever denies:
// an "allow" here would undo a "deny" of Firda's.
const deny = (action, resource = "*") => ({ action, resource, effect: "deny" })

// The lead hands out work and checks it. Code mode and the tools behind it could start chats that no list shows.
const notForTheLead = ["edit", "shell", "execute", "opencode_*", "automation_*", "question"].map((name) => deny(name))
// Ways around the check before a push that an AI takes out of habit. Others exist; see guard.rs.
const noWayAround = ["*--no-verify*", "*hooksPath*", "*send-pack*"].map((command) => deny("shell", command))
// Only the lead hands out work, so every helper there is can be seen, and every question of one.
const notForHelpers = [deny("subagent")]

export default {
  id: "workspace",
  async setup(ctx) {
    await ctx.mcp.transform((editor) => {
      // Directly, and not through code mode: the tools are few, and their names say what they do.
      editor.set("workspace", { type: "local", command: settings.tools, codemode: false, protocol: "legacy" })
    })
    await ctx.agent.transform((editor) => {
      editor.update("lead", (agent) => {
        agent.description = "Hands out work to helpers, checks it, and keeps the workspace in order"
        agent.mode = "primary"
        agent.system = settings.lead
        agent.permissions = [...(agent.permissions ?? []), ...notForTheLead]
      })
      for (const { id, mode } of editor.list().filter((agent) => agent.id !== "lead")) {
        editor.update(id, (agent) => {
          const rules = mode === "primary" ? noWayAround : [...noWayAround, ...notForHelpers]
          agent.permissions = [...(agent.permissions ?? []), ...rules]
        })
      }
    })
    // git run by an AI uses the hooks of the workspace, and git in Firda's own terminal does not. Settings given in the
    // environment win over those in files (git-config, GIT_CONFIG_COUNT).
    await ctx.shell.hook("create.before", (event) => {
      event.env.WORKSPACE_AI_SHELL = "1" // see main.rs
      const count = Number(event.env.GIT_CONFIG_COUNT ?? process.env.GIT_CONFIG_COUNT ?? 0)
      event.env.GIT_CONFIG_COUNT = String(count + 1)
      event.env[`GIT_CONFIG_KEY_${count}`] = "core.hooksPath"
      event.env[`GIT_CONFIG_VALUE_${count}`] = settings.hooks
    })
  },
}
