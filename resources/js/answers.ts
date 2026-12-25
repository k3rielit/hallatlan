import type { RevealedAnswer } from './types';

/** The only way an answer reaches the browser: one card, on request. */
export async function revealAnswer(cardId: string): Promise<RevealedAnswer> {
    const response = await fetch(`/cards/${cardId}/answer`, { headers: { Accept: 'application/json' } });

    if (!response.ok) {
        throw new Error(`The answer could not be loaded (${response.status}).`);
    }

    return (await response.json()) as RevealedAnswer;
}
