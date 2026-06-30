use axum::{
    Router,
    extract::{
        ConnectInfo,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::{Html, IntoResponse},
    routing::get,
};
use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;

async fn index() -> Html<&'static str> {
    Html(
        r#"
<!doctype html>
<body>
  <h1>Echo chat</h1>
  <textarea id="log" rows="20" cols="80" readonly></textarea>
  <br>
  <input id="message" disabled>
  <button id="send" disabled>Send</button>

  <script>
    const log = document.getElementById("log");
    const input = document.getElementById("message");
    const button = document.getElementById("send");

    const proto = location.protocol === "https:" ? "wss" : "ws";
    const url = `${proto}://${location.host}/ws`;
    const ws = new WebSocket(url);

    function add(text) {
      log.value += text + "\n";
      log.scrollTop = log.scrollHeight;
    }

    function sendMessage() {
      if (input.value === "") {
        return;
      }

      add("you: " + input.value);
      ws.send(input.value);
      input.value = "";
    }

    ws.onopen = () => {
      add("connected");
      input.disabled = false;
      button.disabled = false;
    };

    ws.onmessage = (ev) => {
      add("server: " + ev.data);
    };

    ws.onerror = () => {
      add("error");
    };

    ws.onclose = () => {
      add("closed");
      input.disabled = true;
      button.disabled = true;
    };

    input.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") {
        sendMessage();
      }
    });

    button.onclick = sendMessage;
  </script>
</body>
"#,
    )
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, addr))
}

async fn handle_ws(socket: WebSocket, addr: SocketAddr) {
    println!("[{addr}] connected");
    let (mut sender, mut receiver) = socket.split();

    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Text(text) => {
                println!("[{addr}] received text: {text}");
                if let Err(e) = sender.send(Message::text(format!("echo: {text}"))).await {
                    eprintln!("[{addr}] send error: {e}");
                    break;
                }
            }

            Message::Binary(data) => {
                println!("[{addr}] received {} bytes of binary", data.len());
                if let Err(e) = sender.send(Message::Binary(data)).await {
                    eprintln!("[{addr}] send error: {e}");
                    break;
                }
            }

            Message::Close(frame) => {
                println!("[{addr}] closed: {frame:?}");
                break;
            }

            Message::Ping(_) | Message::Pong(_) => {}
        }
    }

    println!("[{addr}] disconnected");
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/", get(index))
        .route("/ws", get(ws_handler));

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
