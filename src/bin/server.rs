use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use pg_graphviz::{Lexer, parse_node, write_dot};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::process::{Command, Stdio};

#[derive(Deserialize)]
struct VisualizeRequest {
    plan: String,
    format: Option<String>, // "dot", "svg", "png"
}

#[derive(Serialize)]
struct VisualizeResponse {
    success: bool,
    message: String,
    dot: Option<String>,
    svg: Option<String>,
}

async fn index() -> impl Responder {
    let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>PostgreSQL Plan Visualizer</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        body {
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            padding: 20px;
        }
        .container {
            max-width: 1400px;
            margin: 0 auto;
            background: white;
            border-radius: 10px;
            box-shadow: 0 10px 40px rgba(0,0,0,0.1);
            overflow: hidden;
        }
        .container.fullscreen-mode {
            display: none;
        }
        header {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 30px;
            text-align: center;
        }
        h1 {
            font-size: 2.5em;
            margin-bottom: 10px;
        }
        .subtitle {
            font-size: 1.1em;
            opacity: 0.9;
        }
        .content {
            display: grid;
            grid-template-columns: 1fr 1fr;
            gap: 20px;
            padding: 30px;
        }
        .panel {
            display: flex;
            flex-direction: column;
        }
        h2 {
            color: #667eea;
            margin-bottom: 15px;
            font-size: 1.5em;
        }
        textarea {
            flex: 1;
            min-height: 400px;
            padding: 15px;
            border: 2px solid #e0e0e0;
            border-radius: 8px;
            font-family: 'Courier New', monospace;
            font-size: 13px;
            resize: vertical;
            transition: border-color 0.3s;
        }
        textarea:focus {
            outline: none;
            border-color: #667eea;
        }
        .controls {
            display: flex;
            gap: 10px;
            margin-top: 15px;
            align-items: center;
        }
        button {
            padding: 12px 30px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            border: none;
            border-radius: 8px;
            font-size: 16px;
            cursor: pointer;
            transition: transform 0.2s, box-shadow 0.2s;
            font-weight: 600;
        }
        button:hover {
            transform: translateY(-2px);
            box-shadow: 0 5px 15px rgba(102, 126, 234, 0.4);
        }
        button:active {
            transform: translateY(0);
        }
        select {
            padding: 10px;
            border: 2px solid #e0e0e0;
            border-radius: 8px;
            font-size: 14px;
            cursor: pointer;
        }
        #output {
            border: 2px solid #e0e0e0;
            border-radius: 8px;
            padding: 20px;
            min-height: 400px;
            background: #f9f9f9;
            overflow: auto;
        }
        #output svg {
            max-width: 100%;
            height: auto;
        }
        .message {
            padding: 15px;
            border-radius: 8px;
            margin-top: 15px;
        }
        .error {
            background: #fee;
            color: #c33;
            border: 1px solid #fcc;
        }
        .success {
            background: #efe;
            color: #3c3;
            border: 1px solid #cfc;
        }
        .loading {
            text-align: center;
            color: #667eea;
            font-size: 1.2em;
        }

        /* Fullscreen viewer styles */
        #fullscreen-viewer {
            display: none;
            position: fixed;
            top: 0;
            left: 0;
            width: 100vw;
            height: 100vh;
            background: white;
            z-index: 9999;
            overflow: hidden;
        }

        #fullscreen-viewer.active {
            display: flex;
            flex-direction: column;
        }

        .fullscreen-header {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 15px 30px;
            display: flex;
            justify-content: space-between;
            align-items: center;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
        }

        .fullscreen-title {
            font-size: 1.5em;
            font-weight: 600;
        }

        .fullscreen-controls {
            display: flex;
            gap: 10px;
            align-items: center;
        }

        .fullscreen-controls button {
            padding: 8px 20px;
            font-size: 14px;
        }

        .fullscreen-controls button.close-btn {
            background: #e74c3c;
        }

        .fullscreen-controls button.close-btn:hover {
            box-shadow: 0 5px 15px rgba(231, 76, 60, 0.4);
        }

        #fullscreen-content {
            flex: 1;
            overflow: auto;
            padding: 20px;
            display: flex;
            justify-content: center;
            align-items: center;
            background: #f9f9f9;
        }

        #fullscreen-content svg {
            max-width: 100%;
            max-height: 100%;
            display: block;
        }

        .zoom-controls {
            display: flex;
            gap: 5px;
        }

        .zoom-controls button {
            padding: 8px 15px;
            min-width: 40px;
        }

        #zoom-level {
            padding: 8px 15px;
            background: rgba(255, 255, 255, 0.2);
            border-radius: 8px;
            font-weight: 600;
        }

        .svg-container {
            transform-origin: center center;
            transition: transform 0.2s ease;
        }
    </style>
</head>
<body>
    <div class="container">
        <header>
            <h1>🗺️ PostgreSQL Plan Visualizer</h1>
            <p class="subtitle">Convert nodeToString output to beautiful Graphviz diagrams</p>
        </header>
        <div class="content">
            <div class="panel">
                <h2>Input: nodeToString Output</h2>
                <textarea id="input" placeholder="Paste your PostgreSQL nodeToString output here..."></textarea>
                <div class="controls">
                    <button onclick="visualize()">Visualize</button>
                    <select id="format">
                        <option value="svg">SVG</option>
                        <option value="png">PNG</option>
                        <option value="dot">DOT</option>
                    </select>
                    <button onclick="clearAll()" style="background: #e74c3c;">Clear</button>
                </div>
                <div id="message"></div>
            </div>
            <div class="panel">
                <h2>Output: Visualization</h2>
                <div id="output">
                    <p style="text-align: center; color: #999; margin-top: 150px;">
                        Visualization will appear here...
                    </p>
                </div>
            </div>
        </div>
    </div>

    <!-- Fullscreen Viewer -->
    <div id="fullscreen-viewer">
        <div class="fullscreen-header">
            <div class="fullscreen-title">🗺️ PostgreSQL Plan Visualization</div>
            <div class="fullscreen-controls">
                <div class="zoom-controls">
                    <button onclick="zoomOut()">−</button>
                    <span id="zoom-level">100%</span>
                    <button onclick="zoomIn()">+</button>
                    <button onclick="resetZoom()">Reset</button>
                </div>
                <button class="close-btn" onclick="closeFullscreen()">✕ Close</button>
            </div>
        </div>
        <div id="fullscreen-content">
            <div class="svg-container" id="svg-container"></div>
        </div>
    </div>

    <script>
        let currentZoom = 1;
        let currentSvg = null;

        async function visualize() {
            const input = document.getElementById('input').value;
            const format = document.getElementById('format').value;
            const output = document.getElementById('output');
            const message = document.getElementById('message');

            if (!input.trim()) {
                showMessage('Please enter some input', 'error');
                return;
            }

            output.innerHTML = '<p class="loading">Processing...</p>';
            message.innerHTML = '';

            try {
                const response = await fetch('/visualize', {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json',
                    },
                    body: JSON.stringify({ plan: input, format: format }),
                });

                const data = await response.json();

                if (data.success) {
                    if (format === 'svg' && data.svg) {
                        output.innerHTML = data.svg;
                        currentSvg = data.svg;
                        // Auto open fullscreen
                        setTimeout(() => openFullscreen(), 300);
                    } else if (format === 'dot' && data.dot) {
                        output.innerHTML = '<pre style="text-align: left;">' + escapeHtml(data.dot) + '</pre>';
                        currentSvg = null;
                    }
                    showMessage('✓ Visualization generated successfully! Click to view fullscreen.', 'success');
                } else {
                    output.innerHTML = '<p style="color: #c33;">Failed to generate visualization</p>';
                    showMessage('✗ ' + data.message, 'error');
                }
            } catch (error) {
                output.innerHTML = '<p style="color: #c33;">Error: ' + error.message + '</p>';
                showMessage('✗ Network error: ' + error.message, 'error');
            }
        }

        function openFullscreen() {
            if (!currentSvg) return;

            const viewer = document.getElementById('fullscreen-viewer');
            const container = document.getElementById('svg-container');
            const mainContainer = document.querySelector('.container');

            container.innerHTML = currentSvg;
            viewer.classList.add('active');
            mainContainer.classList.add('fullscreen-mode');

            currentZoom = 1;
            updateZoomDisplay();
        }

        function closeFullscreen() {
            const viewer = document.getElementById('fullscreen-viewer');
            const mainContainer = document.querySelector('.container');

            viewer.classList.remove('active');
            mainContainer.classList.remove('fullscreen-mode');

            currentZoom = 1;
        }

        function zoomIn() {
            currentZoom = Math.min(currentZoom + 0.2, 3);
            applyZoom();
        }

        function zoomOut() {
            currentZoom = Math.max(currentZoom - 0.2, 0.2);
            applyZoom();
        }

        function resetZoom() {
            currentZoom = 1;
            applyZoom();
        }

        function applyZoom() {
            const container = document.getElementById('svg-container');
            container.style.transform = `scale(${currentZoom})`;
            updateZoomDisplay();
        }

        function updateZoomDisplay() {
            const display = document.getElementById('zoom-level');
            display.textContent = Math.round(currentZoom * 100) + '%';
        }

        // Allow clicking on output to open fullscreen
        document.addEventListener('DOMContentLoaded', function() {
            const output = document.getElementById('output');
            output.addEventListener('click', function(e) {
                if (currentSvg && e.target.closest('svg')) {
                    openFullscreen();
                }
            });
        });

        function showMessage(text, type) {
            const message = document.getElementById('message');
            message.innerHTML = '<div class="message ' + type + '">' + text + '</div>';
        }

        function clearAll() {
            document.getElementById('input').value = '';
            document.getElementById('output').innerHTML = '<p style="text-align: center; color: #999; margin-top: 150px;">Visualization will appear here...</p>';
            document.getElementById('message').innerHTML = '';
        }

        function escapeHtml(text) {
            const div = document.createElement('div');
            div.textContent = text;
            return div.innerHTML;
        }

        // Keyboard shortcuts
        document.addEventListener('keydown', function(e) {
            const viewer = document.getElementById('fullscreen-viewer');
            if (viewer.classList.contains('active')) {
                if (e.key === 'Escape') {
                    closeFullscreen();
                } else if (e.key === '+' || e.key === '=') {
                    zoomIn();
                } else if (e.key === '-') {
                    zoomOut();
                } else if (e.key === '0') {
                    resetZoom();
                }
            }
        });
    </script>
</body>
</html>
    "#;
    HttpResponse::Ok().content_type("text/html").body(html)
}

async fn visualize(req: web::Json<VisualizeRequest>) -> impl Responder {
    let mut lexer = Lexer::new(&req.plan);
    let mut id_counter = 0;

    match parse_node(&mut lexer, &mut id_counter) {
        Ok(root) => {
            // Generate DOT
            let mut dot_buffer = Cursor::new(Vec::new());
            if let Err(e) = write_dot(&root, &mut dot_buffer) {
                return HttpResponse::InternalServerError().json(VisualizeResponse {
                    success: false,
                    message: format!("Failed to generate DOT: {}", e),
                    dot: None,
                    svg: None,
                });
            }

            let dot_string = String::from_utf8(dot_buffer.into_inner()).unwrap();

            let format = req.format.as_deref().unwrap_or("svg");

            match format {
                "dot" => HttpResponse::Ok().json(VisualizeResponse {
                    success: true,
                    message: "DOT generated successfully".to_string(),
                    dot: Some(dot_string),
                    svg: None,
                }),
                "svg" => {
                    // Convert DOT to SVG using graphviz
                    match Command::new("dot")
                        .arg("-Tsvg")
                        .stdin(Stdio::piped())
                        .stdout(Stdio::piped())
                        .spawn()
                    {
                        Ok(mut child) => {
                            if let Some(mut stdin) = child.stdin.take() {
                                use std::io::Write;
                                let _ = stdin.write_all(dot_string.as_bytes());
                            }

                            match child.wait_with_output() {
                                Ok(output) => {
                                    let svg = String::from_utf8_lossy(&output.stdout).to_string();
                                    HttpResponse::Ok().json(VisualizeResponse {
                                        success: true,
                                        message: "SVG generated successfully".to_string(),
                                        dot: Some(dot_string),
                                        svg: Some(svg),
                                    })
                                }
                                Err(e) => {
                                    HttpResponse::InternalServerError().json(VisualizeResponse {
                                        success: false,
                                        message: format!("Failed to execute dot: {}", e),
                                        dot: Some(dot_string),
                                        svg: None,
                                    })
                                }
                            }
                        }
                        Err(e) => HttpResponse::InternalServerError().json(VisualizeResponse {
                            success: false,
                            message: format!(
                                "Failed to spawn dot command (is Graphviz installed?): {}",
                                e
                            ),
                            dot: Some(dot_string),
                            svg: None,
                        }),
                    }
                }
                _ => HttpResponse::BadRequest().json(VisualizeResponse {
                    success: false,
                    message: "Unsupported format".to_string(),
                    dot: None,
                    svg: None,
                }),
            }
        }
        Err(e) => HttpResponse::BadRequest().json(VisualizeResponse {
            success: false,
            message: format!("Parse error: {}", e),
            dot: None,
            svg: None,
        }),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Starting PostgreSQL Plan Visualizer server...");
    println!("📍 Server running at:");
    println!("   - http://127.0.0.1:8080");
    println!("   - http://192.168.0.103:8080");
    println!("📊 Open your browser and paste nodeToString output!");

    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(index))
            .route("/visualize", web::post().to(visualize))
    })
    .bind(("127.0.0.1", 8080))?
    .bind(("192.168.0.103", 8080))?
    .run()
    .await
}
