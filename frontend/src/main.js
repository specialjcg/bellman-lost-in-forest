import { invoke } from '@tauri-apps/api/core'
import { Elm } from './Main.elm'

const app = Elm.Main.init({ node: document.getElementById('app') })

// Each reply echoes its command so Elm knows which request it answers.
app.ports.callBackend.subscribe(async ({ cmd, payload }) => {
  try {
    const data = await invoke(cmd, payload ?? {})
    app.ports.backendReply.send({ cmd, ok: true, data, error: null })
  } catch (err) {
    app.ports.backendReply.send({ cmd, ok: false, data: null, error: String(err) })
  }
})
