
# ConfigBundle


## Properties

Name | Type
------------ | -------------
`automation_repos` | [Array&lt;ConfigAutomationRepo&gt;](ConfigAutomationRepo.md)
`custom_fields` | [Array&lt;ConfigCustomField&gt;](ConfigCustomField.md)
`data` | [ConfigDataSection](ConfigDataSection.md)
`exported_at` | string
`instance` | [ConfigInstanceSection](ConfigInstanceSection.md)
`integrations` | [Array&lt;ConfigIntegration&gt;](ConfigIntegration.md)
`llm_providers` | [Array&lt;ConfigLlmProvider&gt;](ConfigLlmProvider.md)
`option_lists` | [Array&lt;ConfigOptionList&gt;](ConfigOptionList.md)
`projects` | [Array&lt;ConfigProject&gt;](ConfigProject.md)
`roles_memberships` | [ConfigRolesSection](ConfigRolesSection.md)
`version` | string

## Example

```typescript
import type { ConfigBundle } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_repos": null,
  "custom_fields": null,
  "data": null,
  "exported_at": null,
  "instance": null,
  "integrations": null,
  "llm_providers": null,
  "option_lists": null,
  "projects": null,
  "roles_memberships": null,
  "version": null,
} satisfies ConfigBundle

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigBundle
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


