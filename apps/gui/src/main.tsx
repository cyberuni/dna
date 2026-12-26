import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App.tsx'
import { loadSample } from './dna/index.ts'
import './styles.css'

loadSample({ empty: new URLSearchParams(location.search).has('empty') })

createRoot(document.getElementById('root') as HTMLElement).render(
	<StrictMode>
		<App />
	</StrictMode>,
)
