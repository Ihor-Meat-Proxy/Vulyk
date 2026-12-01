
# ImportCaseDraft


## Properties

Name | Type
------------ | -------------
`automation_id` | string
`custom_fields` | { [key: string]: any | null; }
`description` | string
`external_id` | string
`key` | string
`precondition` | string
`priority` | string
`source_fields` | any
`status` | string
`steps` | [Array&lt;ImportStepDraft&gt;](ImportStepDraft.md)
`suite_name` | string
`title` | string

## Example

```typescript
import type { ImportCaseDraft } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "custom_fields": null,
  "description": null,
  "external_id": null,
  "key": null,
  "precondition": null,
  "priority": null,
  "source_fields": null,
  "status": null,
  "steps": null,
  "suite_name": null,
  "title": null,
} satisfies ImportCaseDraft

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ImportCaseDraft
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


