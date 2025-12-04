fetch("/api/hello", {
  headers: {
    Authorization:
      "Bearer eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJleHAiOjB9.iKWmBbs2wUPo7vZkF7C4JJwWax_letfXelSE26zTCS4",
  },
})
  .then((res) => res.text())
  .then((res) => (document.body.innerText = res));
