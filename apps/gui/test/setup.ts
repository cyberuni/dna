import '@testing-library/jest-dom/vitest'
import { cleanup, configure } from '@testing-library/react'
import { afterEach } from 'vitest'

// A shared machine is slower than a desk: give an answer more than the usual second.
configure({ asyncUtilTimeout: 5000 })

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
