// Runs in the page's own world, before its scripts. The client tells what is new itself, so the page is given no notice
// to put up as a card. Hiding the card would not do: the page would still tell the workspace that it was shown and then
// left alone, which turns notices of its kind down for the person.
(() => {
  const ask = window.fetch.bind(window);
  const without = async (answer) => {
    if (!answer.ok) return answer;
    const { item, ...rest } = await answer.json();
    return new Response(JSON.stringify(rest), { headers: { "Content-Type": "application/json" } });
  };
  window.fetch = (input, init) => {
    const answer = ask(input, init);
    return String(input?.url ?? input).endsWith("/notifications.attention.nextcard") ? answer.then(without) : answer;
  };
})();
