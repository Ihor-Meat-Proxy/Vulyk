
# Requirement


## Properties

Name | Type
------------ | -------------
`acceptance_criteria` | string
`created_at` | Date
`custom_fields` | [Array&lt;CustomFieldValue&gt;](CustomFieldValue.md)
`description` | string
`external_id` | string
`external_key` | string
`folder_id` | string
`id` | string
`metadata` | any
`project_id` | string
`source` | string
`title` | string
`updated_at` | Date
`url` | string

## Example

```typescript
import type { Requirement } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "acceptance_criteria": null,
  "created_at": null,
  "custom_fields": null,
  "description": null,
  "external_id": null,
  "external_key": null,
  "folder_id": null,
  "id": null,
  "metadata": null,
  "project_id": null,
  "source": null,
  "title": null,
  "updated_at": null,
  "url": null,
} satisfies Requirement

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Requirement
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


