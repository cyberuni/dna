import { useState } from 'react'
import { init } from './dna/index.ts'

/** A store with no view yet: `init --by <you>`. */
export function Welcome() {
	const [name, setName] = useState('')
	const [error, setError] = useState('')
	return (
		<main className="welcome">
			<h1>Welcome to DNA</h1>
			<p>This store is empty. Say who you are, so that what you record carries your name.</p>
			<form
				onSubmit={(e) => {
					e.preventDefault()
					init(name).catch((refused: Error) => setError(refused.message))
				}}
			>
				<label>
					Your name
					<input value={name} onChange={(e) => setName(e.target.value)} />
				</label>
				<button type="submit">Start</button>
			</form>
			{error && <p role="alert">{error}</p>}
		</main>
	)
}
