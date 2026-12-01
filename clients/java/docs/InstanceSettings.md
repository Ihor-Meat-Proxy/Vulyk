

# InstanceSettings


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**allowedEmailDomains** | **List&lt;String&gt;** |  |  |
|**baseUrl** | **String** |  |  |
|**ciAllowPrivateUrls** | **Boolean** | Admin opt-in: allow plain HTTP and private/LAN/localhost CI destinations. Off by default. Prefer a non-empty [&#x60;Self::ci_url_allowlist&#x60;] in production. (Avoid scheme literals here — OpenAPI is inlined into /api/docs HTML.) |  [optional] |
|**ciUrlAllowlist** | **List&lt;String&gt;** | Optional hosts / CIDRs that may use the private CI opt-in. Empty + opt-in &#x3D; any private/localhost; non-empty &#x3D; only these entries (public HTTPS remotes remain allowed either way). |  [optional] |
|**defaultLocale** | **String** |  |  |
|**defaultRole** | **ProjectRole** |  |  |
|**defaultTheme** | **String** | Default appearance theme for users who have not chosen one. |  |
|**defaultTimezone** | **String** |  |  |
|**instanceName** | **String** |  |  |
|**registrationMode** | **RegistrationMode** |  |  |
|**setupCompleted** | **Boolean** |  |  |



