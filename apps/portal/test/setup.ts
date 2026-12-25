import '@testing-library/jest-dom/vitest'
import { cleanup } from '@testing-library/react'
import { afterEach } from 'vitest'

// jsdom has no modal dialogs. A test without a page has no dialogs at all.
if (typeof HTMLDialogElement !== 'undefined') {
	HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
		this.open = true
	}
	HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
		this.open = false
		this.dispatchEvent(new Event('close'))
	}
}

afterEach(() => {
	if (typeof document === 'undefined') return
	cleanup()
	location.hash = ''
	for (const cookie of document.cookie.split('; ')) {
		// biome-ignore lint/suspicious/noDocumentCookie: a test starts with none
		document.cookie = `${cookie.split('=')[0]}=; max-age=0; path=/`
	}
})
