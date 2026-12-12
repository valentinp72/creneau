import { Metadata } from 'next'

import Button from '/src/components/Button/Button'
import Content from '/src/components/Content/Content'
import Header from '/src/components/Header/Header'
import { P, Ul } from '/src/components/Paragraph/Text'
import Section from '/src/components/Section/Section'
import { SITE_NAME, SITE_URL } from '/src/config/site'
import { useTranslation } from '/src/i18n/server'

import styles from './page.module.scss'

const CONTACT_EMAIL = 'creneau@vpelloin.eu'
const LAST_UPDATED = '2026-12-12'
/** Google Calendar import is only offered when these are configured */
const hasGoogleCalendar = !!process.env.NEXT_PUBLIC_GOOGLE_CLIENT_ID && !!process.env.NEXT_PUBLIC_GOOGLE_API_KEY

const Contact = () => <a href={`mailto:${CONTACT_EMAIL}`}>{CONTACT_EMAIL}</a>

export const generateMetadata = async (): Promise<Metadata> => {
  const { t } = await useTranslation('privacy')

  return {
    title: t('name'),
  }
}

const PolicyFr = () => <>
  <P>{SITE_NAME} (<a href={SITE_URL}>{SITE_URL}</a>) est un service privé, gratuit et non commercial, permettant de trouver des créneaux communs. Cette page explique quelles données sont collectées, pourquoi, et ce qu'elles deviennent.</P>

  <h2>Données collectées</h2>
  <P>Seules les données que vous saisissez vous-même sont enregistrées :</P>
  <Ul>
    <li><strong>Événements</strong> : le nom de l'événement, les dates et horaires proposés et le fuseau horaire.</li>
    <li><strong>Participant·e·s</strong> : le nom que vous indiquez, vos disponibilités et, si vous en choisissez un, un mot de passe. Les mots de passe ne sont jamais stockés en clair : seule une empreinte (bcrypt) est conservée.</li>
    <li><strong>Adresse e-mail de notification</strong> (facultative) : si vous l'indiquez lors de la création d'un événement, elle est conservée avec la langue du site afin de vous envoyer les réponses. Elle n'est jamais affichée aux autres participant·e·s.</li>
  </Ul>
  <P>Toute personne disposant du lien d'un événement peut voir son nom, les noms des participant·e·s et leurs disponibilités. Un mot de passe empêche seulement les autres de modifier vos disponibilités, pas de les consulter.</P>

  <h2>Utilisation des données</h2>
  <P>Les données servent uniquement au fonctionnement du service : afficher les événements et les disponibilités, et envoyer les notifications par e-mail demandées. Elles ne sont ni vendues, ni utilisées à des fins publicitaires, ni partagées en dehors des prestataires listés ci-dessous.</P>
  <P>Le site n'utilise <strong>aucun outil de mesure d'audience, de publicité ou de pistage</strong>.</P>

  <h2>Prestataires</h2>
  <Ul>
    <li><strong>Cloudflare</strong> : le site est accessible via un tunnel Cloudflare. Toutes les requêtes transitent par Cloudflare, qui traite à ce titre des données techniques comme votre adresse IP. <a href="https://www.cloudflare.com/privacypolicy/" target="_blank" rel="noreferrer noopener">Politique de confidentialité de Cloudflare</a>.</li>
    <li><strong>Mailjet</strong> : uniquement si une adresse de notification a été indiquée. Mailjet reçoit cette adresse et le contenu de l'e-mail (nom de l'événement, noms et disponibilités des participant·e·s) pour l'envoyer. <a href="https://www.mailjet.com/legal/privacy-policy/" target="_blank" rel="noreferrer noopener">Politique de confidentialité de Mailjet</a>.</li>
    {hasGoogleCalendar && <li><strong>Google</strong> : uniquement si vous choisissez d'importer vos disponibilités depuis Google Agenda. Vous vous connectez alors directement auprès de Google, et vos agendas sont lus depuis votre navigateur ; ils ne sont pas envoyés à {SITE_NAME}. <a href="https://policies.google.com/privacy" target="_blank" rel="noreferrer noopener">Règles de confidentialité de Google</a>.</li>}
  </Ul>

  <h2>Cookies et stockage local</h2>
  <P>Le site n'utilise que du stockage strictement nécessaire à son fonctionnement : un cookie mémorisant la langue choisie, et le stockage local de votre navigateur pour vos réglages (format horaire, premier jour de la semaine, thème…), la liste des événements récemment consultés et, le cas échéant, le code d'accès permettant de créer des événements. Ces données restent sur votre appareil.</P>

  <h2>Durée de conservation</h2>
  <p className={styles.note}>Les événements, ainsi que les participant·e·s, disponibilités et adresses de notification associés, sont définitivement supprimés après <strong>3 mois</strong> sans consultation.</p>
  <P>Des journaux techniques peuvent être conservés temporairement pour diagnostiquer des problèmes.</P>

  <h2>Sécurité</h2>
  <P>Les échanges avec le site sont chiffrés (HTTPS). Aucune méthode de transmission ou de stockage n'étant sûre à 100 %, évitez toutefois de saisir des informations sensibles dans les noms d'événements ou de participant·e·s.</P>

  <h2>Vos droits</h2>
  <P>Conformément au RGPD, vous pouvez demander l'accès, la rectification ou la suppression de vos données (par exemple retirer votre nom d'un événement, ou supprimer une adresse de notification) en écrivant à <Contact />.</P>

  <h2>Code source</h2>
  <P>{SITE_NAME} est basé sur <a href="https://github.com/GRA0007/crab.fit" target="_blank" rel="noreferrer noopener">Crab Fit</a> et son code source est disponible sur <a href="https://github.com/valentinp72/creneau" target="_blank" rel="noreferrer noopener">GitHub</a>.</P>

  <h2>Modifications</h2>
  <P>Cette politique peut être mise à jour ; la date de dernière modification est indiquée ci-dessous.</P>
  <P>Dernière mise à jour : {LAST_UPDATED}</P>

  <h2>Contact</h2>
  <P>Pour toute question sur cette politique de confidentialité : <Contact />.</P>
</>

const PolicyEn = () => <>
  <P>{SITE_NAME} (<a href={SITE_URL}>{SITE_URL}</a>) is a private, free and non-commercial service to find times that work for everyone. This page explains what data is collected, why, and what happens to it.</P>

  <h2>Data collected</h2>
  <P>Only the data you enter yourself is stored:</P>
  <Ul>
    <li><strong>Events</strong>: the event name, the suggested dates and times, and the timezone.</li>
    <li><strong>Participants</strong>: the name you enter, your availability and, if you choose one, a password. Passwords are never stored in plain text: only a hash (bcrypt) is kept.</li>
    <li><strong>Notification email address</strong> (optional): if you enter one when creating an event, it is stored along with the site language so the responses can be emailed to you. It is never shown to other participants.</li>
  </Ul>
  <P>Anyone with the link to an event can see its name, the participants' names and their availability. A password only stops others from changing your availability, not from viewing it.</P>

  <h2>How data is used</h2>
  <P>Data is only used to run the service: showing events and availability, and sending the email notifications you asked for. It is not sold, not used for advertising, and not shared outside of the providers listed below.</P>
  <P>The site uses <strong>no analytics, advertising or tracking tools</strong>.</P>

  <h2>Service providers</h2>
  <Ul>
    <li><strong>Cloudflare</strong>: the site is served through a Cloudflare tunnel. All requests go through Cloudflare, which processes technical data such as your IP address. <a href="https://www.cloudflare.com/privacypolicy/" target="_blank" rel="noreferrer noopener">Cloudflare privacy policy</a>.</li>
    <li><strong>Mailjet</strong>: only if a notification email address was entered. Mailjet receives that address and the email content (event name, participants' names and availability) in order to deliver it. <a href="https://www.mailjet.com/legal/privacy-policy/" target="_blank" rel="noreferrer noopener">Mailjet privacy policy</a>.</li>
    {hasGoogleCalendar && <li><strong>Google</strong>: only if you choose to import your availability from Google Calendar. You then sign in with Google directly, and your calendars are read in your browser; they are not sent to {SITE_NAME}. <a href="https://policies.google.com/privacy" target="_blank" rel="noreferrer noopener">Google privacy policy</a>.</li>}
  </Ul>

  <h2>Cookies and local storage</h2>
  <P>The site only uses storage that is strictly needed for it to work: a cookie remembering your chosen language, and your browser's local storage for your settings (time format, week start, theme…), the list of recently visited events and, if you entered one, the access code used to create events. This data stays on your device.</P>

  <h2>Retention</h2>
  <p className={styles.note}>Events, along with their participants, availability and notification addresses, are permanently erased after <strong>3 months</strong> without being visited.</p>
  <P>Technical logs may be kept temporarily to troubleshoot problems.</P>

  <h2>Security</h2>
  <P>Connections to the site are encrypted (HTTPS). No method of transmission or storage is 100% secure, so avoid entering sensitive information in event or participant names.</P>

  <h2>Your rights</h2>
  <P>Under the GDPR, you can ask to access, correct or delete your data (for example removing your name from an event, or deleting a notification address) by writing to <Contact />.</P>

  <h2>Source code</h2>
  <P>{SITE_NAME} is based on <a href="https://github.com/GRA0007/crab.fit" target="_blank" rel="noreferrer noopener">Crab Fit</a> and its source code is available on <a href="https://github.com/valentinp72/creneau" target="_blank" rel="noreferrer noopener">GitHub</a>.</P>

  <h2>Changes</h2>
  <P>This policy may be updated; the date of the last change is shown below.</P>
  <P>Last updated: {LAST_UPDATED}</P>

  <h2>Contact</h2>
  <P>For any question about this privacy policy: <Contact />.</P>
</>

const Page = async () => {
  const { t, i18n } = await useTranslation(['common', 'privacy'])

  return <>
    <Content>
      <Header />

      <h1>{t('privacy:name')}</h1>

      <h3>{SITE_NAME}</h3>
      <div id="policy">
        {i18n.language.startsWith('en') ? <PolicyEn /> : <PolicyFr />}
      </div>
    </Content>

    <Section>
      <Content isCentered>
        <Button href="/">{t('common:cta')}</Button>
      </Content>
    </Section>
  </>
}

export default Page
