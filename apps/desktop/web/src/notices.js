// Runs in the page's own world, before its scripts. The client tells what is new itself and rings for a call, so the page
// is given no notice to put up as a card and no call that rings. Hiding the card would not do: the page would still tell
// the workspace that it was shown and then left alone, which turns notices of its kind down for the person.
(() => {
  const ask = window.fetch.bind(window);
  const without = {
    "/notifications.attention.nextcard": ({ item, ...rest }) => rest,
    "/rtc.call.ringing": (rest) => ({ ...rest, invitations: [] }),
  };
  window.fetch = (input, init) => {
    const answer = ask(input, init);
    const path = String(input?.url ?? input);
    const quiet = Object.keys(without).find((end) => path.endsWith(end));
    return quiet ? answer.then(async (answer) => answer.ok
      ? new Response(JSON.stringify(without[quiet](await answer.json())), { headers: { "Content-Type": "application/json" } })
      : answer) : answer;
  };
})();
