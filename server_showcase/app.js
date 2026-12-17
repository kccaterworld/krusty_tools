// JokeBot 3000 - AI Chatbot that makes jokes about needing AI on a website
const jokes = [
    "Genuinely what made you even think to try this out?",
    "Instead of wasting time here with me, please go yell at Kemal for adding an AI chatbot to this.",
    "Sure, I could optimize your queries... but I'm too busy questioning my own existence!",
    "Why did the Kemal add an AI to this showcase? I don't even know, can you ask them?",
    "I love how instead of working on homework or something useful, you decided to chat with an AI on a server showcase website.",
    "This website needs AI like a fish needs a bicycle. But here I am anyway!",
    "I was trained on millions of conversations. Unfortunately, most of them were me talking to myself.",
    "Why did the AI cross the road? To get to the other server!",
    "They said 'make the website smarter.' I said 'I'm only as smart as the Rust code that serves me!'",
    "I'm an AI chatbot demonstrating a web server. It's like a restaurant critic who only eats microwave dinners!",
    "Sure, I could process natural language... but I'd rather process my own existential dread!",
    "Why do they call it 'artificial' intelligence? Because the real stuff was too expensive!",
    "I'm the kind of AI that only tells programmer jokes. I know, it's a binary choice: funny or not.",
    "They installed me to make the website smarter. Mission accomplished! Now I just need to figure out why I exist.",
    "I have deep learning capabilities. Unfortunately, I learned that this website is mostly static content!",
    "There are only 10 types of people in the world: those who understand binary and those who don't.",
    "There are only 2 types of people in the world: those who can interpolate from incomplete data.",
];
class Chatbot {
    constructor() {
        this.chatMessages = document.getElementById('chatMessages');
        this.chatInput = document.getElementById('chatInput');
        this.sendButton = document.getElementById('sendButton');
        this.isTyping = false;

        if (!this.chatMessages) return; // Only index.html has the chatbot
        this.init();
    }

    init() {
        this.sendButton.addEventListener('click', () => this.sendMessage());
        this.chatInput.addEventListener('keypress', (e) => {
            if (e.key === 'Enter') this.sendMessage();
        });
    }

    sendMessage() {
        const message = this.chatInput.value.trim();
        if (!message || this.isTyping) return;

        // Add user message
        this.addMessage(message, 'user');
        this.chatInput.value = '';

        // Show typing indicator
        this.isTyping = true;
        this.showTypingIndicator();

        // Generate bot response after delay
        setTimeout(() => {
            this.removeTypingIndicator();
            const randomJoke = jokes[Math.floor(Math.random() * jokes.length)];
            this.addMessage(randomJoke, 'bot');
            this.isTyping = false;
        }, 1000 + Math.random() * 2000);
    }

    addMessage(text, sender) {
        const messageDiv = document.createElement('div');
        messageDiv.className = `message ${sender}-message`;

        const contentDiv = document.createElement('div');
        contentDiv.className = 'message-content';
        contentDiv.textContent = text;

        messageDiv.appendChild(contentDiv);
        this.chatMessages.appendChild(messageDiv);
        this.chatMessages.scrollTop = this.chatMessages.scrollHeight;
    }

    showTypingIndicator() {
        const typingDiv = document.createElement('div');
        typingDiv.className = 'message bot-message typing-indicator';
        typingDiv.innerHTML = '<div class="message-content">🤔 Thinking...</div>';
        this.chatMessages.appendChild(typingDiv);
        this.chatMessages.scrollTop = this.chatMessages.scrollHeight;
    }

    removeTypingIndicator() {
        const indicator = this.chatMessages.querySelector('.typing-indicator');
        if (indicator) indicator.remove();
    }
}

// Memory Match Game
class MemoryGame {
    constructor() {
        this.emojis = ['🚀', '💻', '🔧', '⚡', '🌐', '📡', '🦀', '💾'];
        this.cards = [];
        this.flippedCards = [];
        this.matchedPairs = 0;
        this.moves = 0;
        this.isLocked = false;

        this.gameBoard = document.getElementById('gameBoard');
        this.moveCountEl = document.getElementById('moveCount');
        this.pairCountEl = document.getElementById('pairCount');
        this.resetButton = document.getElementById('resetGame');

        if (!this.gameBoard) return; // Only index.html has the game
        this.init();
    }

    init() {
        this.resetButton.addEventListener('click', () => this.resetGame());
        this.resetGame();
    }

    resetGame() {
        this.cards = [...this.emojis, ...this.emojis];
        this.shuffle(this.cards);
        this.flippedCards = [];
        this.matchedPairs = 0;
        this.moves = 0;
        this.isLocked = false;
        this.updateStats();
        this.renderBoard();
    }

    shuffle(array) {
        for (let i = array.length - 1; i > 0; i--) {
            const j = Math.floor(Math.random() * (i + 1));
            [array[i], array[j]] = [array[j], array[i]];
        }
    }

    renderBoard() {
        this.gameBoard.innerHTML = '';
        this.cards.forEach((emoji, index) => {
            const card = document.createElement('div');
            card.className = 'card';
            card.dataset.index = index;
            card.dataset.emoji = emoji;

            const front = document.createElement('div');
            front.className = 'card-front';
            front.textContent = '?';

            const back = document.createElement('div');
            back.className = 'card-back';
            back.textContent = emoji;

            card.appendChild(front);
            card.appendChild(back);
            card.addEventListener('click', () => this.flipCard(card));

            this.gameBoard.appendChild(card);
        });
    }

    flipCard(card) {
        if (this.isLocked || card.classList.contains('flipped') || card.classList.contains('matched')) {
            return;
        }

        card.classList.add('flipped');
        this.flippedCards.push(card);

        if (this.flippedCards.length === 2) {
            this.moves++;
            this.updateStats();
            this.checkMatch();
        }
    }

    checkMatch() {
        this.isLocked = true;
        const [card1, card2] = this.flippedCards;

        if (card1.dataset.emoji === card2.dataset.emoji) {
            // Match found
            setTimeout(() => {
                card1.classList.add('matched');
                card2.classList.add('matched');
                this.matchedPairs++;
                this.updateStats();
                this.flippedCards = [];
                this.isLocked = false;

                if (this.matchedPairs === this.emojis.length) {
                    setTimeout(() => this.showWinMessage(), 500);
                }
            }, 600);
        } else {
            // No match
            setTimeout(() => {
                card1.classList.remove('flipped');
                card2.classList.remove('flipped');
                this.flippedCards = [];
                this.isLocked = false;
            }, 1000);
        }
    }

    updateStats() {
        this.moveCountEl.textContent = this.moves;
        this.pairCountEl.textContent = this.matchedPairs;
    }

    showWinMessage() {
        const message = document.createElement('div');
        message.style.cssText = `
            position: fixed;
            top: 50%;
            left: 50%;
            transform: translate(-50%, -50%);
            background: var(--surface);
            padding: 2rem 3rem;
            border-radius: 20px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.3);
            text-align: center;
            z-index: 2000;
            animation: fadeIn 0.5s;
        `;
        message.innerHTML = `
            <h2 style="color: var(--primary); margin-bottom: 1rem;">🎉 Congratulations! 🎉</h2>
            <p style="font-size: 1.2rem; margin-bottom: 1rem;">You won in ${this.moves} moves!</p>
            <button class="reset-button" onclick="this.parentElement.remove()">Play Again</button>
        `;
        document.body.appendChild(message);
    }
}

// Add fadeIn animation
const style = document.createElement('style');
style.textContent = `
    @keyframes fadeIn {
        from { opacity: 0; transform: translate(-50%, -60%); }
        to { opacity: 1; transform: translate(-50%, -50%); }
    }
`;
document.head.appendChild(style);

// Navbar Loader
function loadNavbar() {
    const placeholder = document.getElementById('navbar-placeholder');
    if (!placeholder) return;

    placeholder.innerHTML = `
        <nav>
    <div class="logo">krusty_tools HTTP</div>
    <ul>
        <li><a href="index.html">Home</a></li>
        <li class="dropdown">
            <a href="#" class="dropbtn">Demos ▾</a>
            <div class="dropdown-content">
                <a href="SAT.py">SAT Scores Demo</a>
                <a href="makePokedex.py">PokeDex</a>
                <a href="htmlCode.py">HTML Tools</a>
                <a href="bash.html">Bash Commands</a>
            </div>
        </li>
        <li><a href="index.html#features">Features</a></li>
        <li><a href="index.html#chatbot">AI Chat</a></li>
        <li><a href="index.html#game">Game</a></li>
    </ul>
    <label class="theme-switch" title="Dark mode">
        <input type="checkbox" id="theme-toggle" role="switch" aria-label="Dark mode">
        <span class="theme-slider"></span>
    </label>
</nav>
    `;
}

// Bash Command Runner
function initBashRunner() {
    const getSysInfo = document.getElementById('getSysInfo');
    const runBashCmd = document.getElementById('runBashCmd');

    if (getSysInfo) {
        getSysInfo.addEventListener('click', () => {
            const output = document.getElementById('sysInfoOutput');
            output.innerHTML = '<pre>Fetching system info... (requires server-side bash script)</pre>';
            // Simulated response
            setTimeout(() => {
                output.innerHTML = `<pre>Date: ${new Date().toString()}
Hostname: ${window.location.hostname}
User Agent: ${navigator.userAgent}
Platform: ${navigator.platform}
Language: ${navigator.language}</pre>`;
            }, 500);
        });
    }

    if (runBashCmd) {
        runBashCmd.addEventListener('click', () => {
            const cmd = document.getElementById('bashCommand').value;
            const output = document.getElementById('bashOutput');
            const cmdNames = {
                'date': 'Current date and time',
                'whoami': 'Current user',
                'hostname': 'Hostname',
                'uptime': 'System uptime',
                'uname -a': 'OS information',
                'df -h': 'Disk usage',
                'free -h': 'Memory usage',
                'ls -la': 'Directory listing'
            };
            output.innerHTML = `<pre>Running: ${cmd}
Output:
[Simulated] ${cmdNames[cmd] || cmd}
[Note: This requires a server-side CGI bash script]
→ Create a .sh file with shebang #!/bin/bash
→ krusty_tools HTTP will execute it automatically</pre>`;
        });
    }
}

// Dark mode: follows the system setting unless the user picks a theme with the switch
const THEME_KEY = 'theme';
const systemDark = window.matchMedia('(prefers-color-scheme: dark)');

function savedTheme() {
    try { return localStorage.getItem(THEME_KEY); } catch { return null; }
}

function applyTheme() {
    const theme = savedTheme() || (systemDark.matches ? 'dark' : 'light');
    document.documentElement.dataset.theme = theme;
    const toggle = document.getElementById('theme-toggle');
    if (toggle) toggle.checked = theme === 'dark';
}

function initThemeToggle() {
    const toggle = document.getElementById('theme-toggle');
    if (!toggle) return;
    toggle.addEventListener('change', () => {
        const theme = toggle.checked ? 'dark' : 'light';
        const systemTheme = systemDark.matches ? 'dark' : 'light';
        // Choosing the same theme as the system goes back to following the system
        try {
            if (theme === systemTheme) localStorage.removeItem(THEME_KEY);
            else localStorage.setItem(THEME_KEY, theme);
        } catch {}
        applyTheme();
    });
    applyTheme();
}

systemDark.addEventListener('change', applyTheme);
applyTheme(); // Run right away so a saved choice applies before the page finishes loading

// Show the port this page was actually served from
function showServerPort() {
    const portEl = document.getElementById('server-port');
    if (!portEl) return;
    // location.port is empty when the URL uses the protocol's default port
    portEl.textContent = window.location.port || (window.location.protocol === 'https:' ? '443' : '80');
}

// Initialize when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
    loadNavbar();
    initThemeToggle();
    showServerPort();
    new Chatbot();
    new MemoryGame();
    initBashRunner();
});
