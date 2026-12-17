/**
 * Greeting widget: the Greeting module's UI packaged as a framework-agnostic
 * custom element, so that applications which are not part of this workspace
 * can embed it with a plain <greeting-panel> tag.
 *
 * The component itself is untouched — it is the same GreetingList the shell
 * uses, imported through the greeting library's public API.
 */

import { createCustomElement } from '@angular/elements';
import { provideHttpClient } from '@angular/common/http';
import { createApplication } from '@angular/platform-browser';
import { GreetingList } from 'greeting';

createApplication({ providers: [provideHttpClient()] }).then((appRef) => {
  const GreetingPanel = createCustomElement(GreetingList, {
    injector: appRef.injector,
  });
  customElements.define('greeting-panel', GreetingPanel);
});
