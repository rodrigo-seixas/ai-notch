import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

// O menu de contexto do navegador (Voltar, Atualizar, Imprimir...) não faz
// sentido num app; o WebView2 mostra esse menu se a página não o bloquear.
document.addEventListener("contextmenu", (event) => event.preventDefault());

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
