use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use pg_graphviz::{Lexer, parse_node, write_dot};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

#[derive(Deserialize)]
struct VisualizeRequest {
    plan: String,
}

#[derive(Serialize)]
struct VisualizeResponse {
    success: bool,
    message: String,
    dot: Option<String>,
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
        .container.hidden {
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
            flex-wrap: wrap;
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
        button:disabled {
            opacity: 0.5;
            cursor: not-allowed;
            transform: none;
        }
        button.secondary {
            background: #95a5a6;
        }
        button.danger {
            background: #e74c3c;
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

        /* Fullscreen Viewer */
        #fullscreen-viewer {
            display: none;
            position: fixed;
            top: 0;
            left: 0;
            width: 100vw;
            height: 100vh;
            background: #2c3e50;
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
            box-shadow: 0 2px 10px rgba(0,0,0,0.3);
        }

        .fullscreen-title {
            font-size: 1.5em;
            font-weight: 600;
        }

        .fullscreen-controls {
            display: flex;
            gap: 15px;
            align-items: center;
            flex-wrap: wrap;
        }

        .control-group {
            display: flex;
            gap: 5px;
            align-items: center;
            background: rgba(255, 255, 255, 0.1);
            padding: 5px;
            border-radius: 8px;
        }

        .fullscreen-controls button {
            padding: 8px 20px;
            font-size: 14px;
        }

        .fullscreen-controls button.icon-btn {
            padding: 8px 12px;
            min-width: 40px;
        }

        .fullscreen-controls button.close-btn {
            background: #e74c3c;
        }

        #zoom-level {
            padding: 8px 15px;
            background: rgba(255, 255, 255, 0.2);
            border-radius: 8px;
            font-weight: 600;
            min-width: 60px;
            text-align: center;
        }

        #fullscreen-content {
            flex: 1;
            overflow: hidden;
            position: relative;
            background: #34495e;
        }

        #svg-container {
            width: 100%;
            height: 100%;
            display: flex;
            justify-content: center;
            align-items: center;
            cursor: grab;
            overflow: hidden;
        }

        #svg-container.grabbing {
            cursor: grabbing;
        }

        #svg-wrapper {
            transform-origin: center center;
            transition: transform 0.1s ease-out;
        }

        #svg-wrapper svg {
            display: block;
        }

        .spinner {
            border: 4px solid rgba(255, 255, 255, 0.3);
            border-top: 4px solid white;
            border-radius: 50%;
            width: 40px;
            height: 40px;
            animation: spin 1s linear infinite;
            margin: 0 auto;
        }

        @keyframes spin {
            0% { transform: rotate(0deg); }
            100% { transform: rotate(360deg); }
        }

        .help-text {
            font-size: 12px;
            color: rgba(255, 255, 255, 0.8);
            padding: 5px 10px;
        }
    </style>
</head>
<body>
    <div class="container" id="main-container">
        <header>
            <h1>🗺️ PostgreSQL Plan Visualizer</h1>
            <p class="subtitle">Convert nodeToString output to beautiful Graphviz diagrams</p>
        </header>
        <div class="content">
            <div class="panel">
                <h2>Input: nodeToString Output</h2>
                <textarea id="input" placeholder="Paste your PostgreSQL nodeToString output here..."></textarea>
                <div class="controls">
                    <button onclick="visualize()">🎨 Visualize</button>
                    <button onclick="clearAll()" class="danger">🗑️ Clear</button>
                </div>
                <div id="message"></div>
            </div>
            <div class="panel">
                <h2>Output: Preview</h2>
                <div id="output">
                    <p style="text-align: center; color: #999; margin-top: 150px;">
                        📊 Visualization will appear here...<br><br>
                        <small>Click "Visualize" to generate the diagram</small>
                    </p>
                </div>
                <div class="controls">
                    <button onclick="openFullscreen()" id="fullscreen-btn" style="display: none;">
                        🔍 View Fullscreen
                    </button>
                </div>
            </div>
        </div>
    </div>

    <!-- Fullscreen Viewer -->
    <div id="fullscreen-viewer">
        <div class="fullscreen-header">
            <div class="fullscreen-title">🗺️ PostgreSQL Plan Visualization</div>
            <div class="fullscreen-controls">
                <div class="control-group">
                    <button onclick="zoomOut()" class="icon-btn" title="Zoom Out (-)">−</button>
                    <span id="zoom-level">100%</span>
                    <button onclick="zoomIn()" class="icon-btn" title="Zoom In (+)">+</button>
                </div>
                <div class="control-group">
                    <button onclick="resetView()" title="Reset View (R)">🔄 Reset</button>
                    <button onclick="fitToScreen()" title="Fit to Screen (F)">📐 Fit</button>
                </div>
                <span class="help-text">💡 Drag to pan | Scroll to zoom</span>
                <button class="close-btn" onclick="closeFullscreen()">✕ Close</button>
            </div>
        </div>
        <div id="fullscreen-content">
            <div id="svg-container">
                <div id="svg-wrapper"></div>
            </div>
        </div>
    </div>

    <!-- Load Graphviz WASM Library -->
    <script src="https://unpkg.com/@hpcc-js/wasm@2.5.0/dist/graphviz.umd.js"></script>

    <script>
        let currentDot = null;
        let currentZoom = 1;
        let translateX = 0;
        let translateY = 0;
        let isDragging = false;
        let dragStartX = 0;
        let dragStartY = 0;
        let graphviz = null;

        // Initialize Graphviz
        async function initGraphviz() {
            if (!graphviz) {
                try {
                    graphviz = await window["@hpcc-js/wasm"].Graphviz.load();
                    console.log("✓ Graphviz WASM loaded successfully");
                } catch (error) {
                    console.error("Failed to load Graphviz:", error);
                    showMessage('Failed to load Graphviz engine', 'error');
                }
            }
            return graphviz;
        }

        async function visualize() {
            const input = document.getElementById('input').value;
            const output = document.getElementById('output');
            const message = document.getElementById('message');

            if (!input.trim()) {
                showMessage('Please enter some input', 'error');
                return;
            }

            output.innerHTML = '<div class="loading"><div class="spinner"></div><p style="margin-top: 20px;">Processing...</p></div>';
            message.innerHTML = '';

            try {
                // Step 1: Get DOT from server
                const response = await fetch('/visualize', {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json',
                    },
                    body: JSON.stringify({ plan: input }),
                });

                const data = await response.json();

                if (data.success && data.dot) {
                    currentDot = data.dot;

                    // Step 2: Render DOT to SVG using client-side Graphviz
                    await renderDotToSvg(data.dot, 'output');

                    document.getElementById('fullscreen-btn').style.display = 'inline-block';
                    showMessage('✓ Visualization generated successfully! Click "View Fullscreen" for better experience.', 'success');
                } else {
                    output.innerHTML = '<p style="color: #c33;">Failed to generate visualization</p>';
                    showMessage('✗ ' + data.message, 'error');
                    currentDot = null;
                }
            } catch (error) {
                output.innerHTML = '<p style="color: #c33;">Error: ' + error.message + '</p>';
                showMessage('✗ Network error: ' + error.message, 'error');
                currentDot = null;
            }
        }

        async function renderDotToSvg(dot, containerId) {
            const gv = await initGraphviz();
            if (!gv) {
                throw new Error("Graphviz not initialized");
            }

            try {
                const svg = await gv.dot(dot);
                document.getElementById(containerId).innerHTML = svg;
            } catch (error) {
                console.error("Graphviz render error:", error);
                throw new Error("Failed to render DOT: " + error.message);
            }
        }

        async function openFullscreen() {
            if (!currentDot) return;

            const viewer = document.getElementById('fullscreen-viewer');
            const container = document.getElementById('main-container');
            const wrapper = document.getElementById('svg-wrapper');

            viewer.classList.add('active');
            container.classList.add('hidden');

            // Render in fullscreen
            wrapper.innerHTML = '<div class="loading"><div class="spinner"></div><p style="margin-top: 20px; color: white;">Rendering...</p></div>';

            try {
                const gv = await initGraphviz();
                const svg = await gv.dot(currentDot);
                wrapper.innerHTML = svg;

                resetView();
                setupPanZoom();
            } catch (error) {
                wrapper.innerHTML = '<p style="color: #e74c3c;">Failed to render: ' + error.message + '</p>';
            }
        }

        function closeFullscreen() {
            const viewer = document.getElementById('fullscreen-viewer');
            const container = document.getElementById('main-container');

            viewer.classList.remove('active');
            container.classList.remove('hidden');

            resetView();
        }

        function setupPanZoom() {
            const container = document.getElementById('svg-container');
            const wrapper = document.getElementById('svg-wrapper');

            // Mouse drag
            container.addEventListener('mousedown', (e) => {
                if (e.button === 0) { // Left mouse button
                    isDragging = true;
                    dragStartX = e.clientX - translateX;
                    dragStartY = e.clientY - translateY;
                    container.classList.add('grabbing');
                }
            });

            document.addEventListener('mousemove', (e) => {
                if (isDragging) {
                    translateX = e.clientX - dragStartX;
                    translateY = e.clientY - dragStartY;
                    updateTransform();
                }
            });

            document.addEventListener('mouseup', () => {
                isDragging = false;
                container.classList.remove('grabbing');
            });

            // Mouse wheel zoom
            container.addEventListener('wheel', (e) => {
                e.preventDefault();
                const delta = e.deltaY > 0 ? -0.01 : 0.01;
                currentZoom = Math.max(0.1, Math.min(5, currentZoom + delta));
                updateTransform();
            }, { passive: false });

            // Touch support
            let touchStartDistance = 0;
            let touchStartZoom = 1;

            container.addEventListener('touchstart', (e) => {
                if (e.touches.length === 2) {
                    touchStartDistance = getTouchDistance(e.touches);
                    touchStartZoom = currentZoom;
                } else if (e.touches.length === 1) {
                    isDragging = true;
                    dragStartX = e.touches[0].clientX - translateX;
                    dragStartY = e.touches[0].clientY - translateY;
                }
            });

            container.addEventListener('touchmove', (e) => {
                e.preventDefault();
                if (e.touches.length === 2) {
                    const distance = getTouchDistance(e.touches);
                    currentZoom = touchStartZoom * (distance / touchStartDistance);
                    currentZoom = Math.max(0.1, Math.min(5, currentZoom));
                    updateTransform();
                } else if (e.touches.length === 1 && isDragging) {
                    translateX = e.touches[0].clientX - dragStartX;
                    translateY = e.touches[0].clientY - dragStartY;
                    updateTransform();
                }
            }, { passive: false });

            container.addEventListener('touchend', () => {
                isDragging = false;
            });
        }

        function getTouchDistance(touches) {
            const dx = touches[0].clientX - touches[1].clientX;
            const dy = touches[0].clientY - touches[1].clientY;
            return Math.sqrt(dx * dx + dy * dy);
        }

        function updateTransform() {
            const wrapper = document.getElementById('svg-wrapper');
            wrapper.style.transform = `translate(${translateX}px, ${translateY}px) scale(${currentZoom})`;
            updateZoomDisplay();
        }

        function updateZoomDisplay() {
            const display = document.getElementById('zoom-level');
            display.textContent = Math.round(currentZoom * 100) + '%';
        }

        function zoomIn() {
            currentZoom = Math.min(currentZoom * 1.2, 5);
            updateTransform();
        }

        function zoomOut() {
            currentZoom = Math.max(currentZoom / 1.2, 0.1);
            updateTransform();
        }

        function resetView() {
            currentZoom = 1;
            translateX = 0;
            translateY = 0;
            updateTransform();
        }

        function fitToScreen() {
            const wrapper = document.getElementById('svg-wrapper');
            const container = document.getElementById('svg-container');
            const svg = wrapper.querySelector('svg');

            if (!svg) return;

            const svgRect = svg.getBBox();
            const containerRect = container.getBoundingClientRect();

            const scaleX = containerRect.width / svgRect.width;
            const scaleY = containerRect.height / svgRect.height;

            currentZoom = Math.min(scaleX, scaleY) * 0.9;
            translateX = 0;
            translateY = 0;
            updateTransform();
        }

        function showMessage(text, type) {
            const message = document.getElementById('message');
            message.innerHTML = '<div class="message ' + type + '">' + text + '</div>';
        }

        function clearAll() {
            document.getElementById('input').value = '';
            document.getElementById('output').innerHTML = '<p style="text-align: center; color: #999; margin-top: 150px;">📊 Visualization will appear here...<br><br><small>Click "Visualize" to generate the diagram</small></p>';
            document.getElementById('message').innerHTML = '';
            document.getElementById('fullscreen-btn').style.display = 'none';
            currentDot = null;
        }

        // Keyboard shortcuts
        document.addEventListener('keydown', function(e) {
            const viewer = document.getElementById('fullscreen-viewer');
            if (viewer.classList.contains('active')) {
                switch(e.key) {
                    case 'Escape':
                        closeFullscreen();
                        break;
                    case '+':
                    case '=':
                        zoomIn();
                        break;
                    case '-':
                        zoomOut();
                        break;
                    case '0':
                    case 'r':
                    case 'R':
                        resetView();
                        break;
                    case 'f':
                    case 'F':
                        fitToScreen();
                        break;
                }
            }
        });

        // Initialize Graphviz on page load
        initGraphviz();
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
                });
            }

            let dot_string = String::from_utf8(dot_buffer.into_inner()).unwrap();

            HttpResponse::Ok().json(VisualizeResponse {
                success: true,
                message: "DOT generated successfully".to_string(),
                dot: Some(dot_string),
            })
        }
        Err(e) => HttpResponse::BadRequest().json(VisualizeResponse {
            success: false,
            message: format!("Parse error: {}", e),
            dot: None,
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
    println!("✨ Using client-side rendering (no Graphviz installation required)");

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
